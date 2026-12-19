//! Soffitta Clipboard history: keeps the last texts you copied, so you can copy one of them
//! again. It lives in the tray; Ctrl+Alt+V brings the window up.
//!
//! Privacy: the history is kept in memory only and is gone when the app quits; nothing is
//! written to disk. On Windows, copies that password managers mark as private are skipped.
//! Pause stops the recording at any time.

mod settings;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

/// A copied text bigger than this (100 KB) is not kept.
const MAX_TEXT: usize = 100 * 1024;
const POLL: Duration = Duration::from_millis(600);

#[derive(Clone, serde::Serialize, Debug, PartialEq)]
struct Entry {
    id: u64,
    text: String,
    at: f64,
}

struct History {
    items: VecDeque<Entry>,
    next: u64,
    max: usize,
    paused: bool,
    /// Text this app just put on the clipboard (not a new copy by the person).
    ours: Option<String>,
}

impl Default for History {
    fn default() -> Self {
        History { items: VecDeque::new(), next: 1, max: 50, paused: false, ours: None }
    }
}

impl History {
    /// Adds a copied text at the top (moving it there if it is already in the list).
    /// Returns true when the list changed.
    fn add(&mut self, text: &str, at: f64) -> bool {
        if text.trim().is_empty() || text.len() > MAX_TEXT {
            return false;
        }
        if self.items.front().map(|e| e.text == text).unwrap_or(false) {
            return false;
        }
        let old = self.items.iter().position(|e| e.text == text);
        let entry = match old {
            Some(i) => {
                let mut e = self.items.remove(i).expect("index from position");
                e.at = at;
                e
            }
            None => {
                let e = Entry { id: self.next, text: text.to_string(), at };
                self.next += 1;
                e
            }
        };
        self.items.push_front(entry);
        self.items.truncate(self.max);
        true
    }

    fn remove(&mut self, id: u64) {
        self.items.retain(|e| e.id != id);
    }

    fn set_max(&mut self, max: usize) {
        self.max = max.clamp(10, 200);
        self.items.truncate(self.max);
    }
}

#[derive(Clone, Default)]
struct Store(Arc<Mutex<History>>);

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0)
}

/// Windows: password managers and others mark private copies with these formats.
#[cfg(windows)]
fn private_copy() -> bool {
    use windows_sys::Win32::System::DataExchange::{IsClipboardFormatAvailable, RegisterClipboardFormatW};
    ["ExcludeClipboardContentFromMonitorProcessing", "Clipboard Viewer Ignore"].iter().any(|name| {
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let f = unsafe { RegisterClipboardFormatW(wide.as_ptr()) };
        f != 0 && unsafe { IsClipboardFormatAvailable(f) } != 0
    })
}

#[cfg(not(windows))]
fn private_copy() -> bool {
    false
}

fn watch(app: AppHandle, store: Store) {
    let mut cb = loop {
        match arboard::Clipboard::new() {
            Ok(c) => break c,
            Err(_) => std::thread::sleep(Duration::from_secs(2)),
        }
    };
    let mut last = String::new();
    loop {
        std::thread::sleep(POLL);
        let paused = store.0.lock().map(|h| h.paused).unwrap_or(true);
        if paused || private_copy() {
            continue;
        }
        let Ok(text) = cb.get_text() else { continue };
        if text == last {
            continue;
        }
        last = text.clone();
        let changed = match store.0.lock() {
            Ok(mut h) => {
                if h.ours.as_deref() == Some(text.as_str()) {
                    h.ours = None;
                    false
                } else {
                    h.add(&text, now_ms())
                }
            }
            Err(_) => false,
        };
        if changed {
            let _ = app.emit_to("main", "changed", ());
        }
    }
}

#[derive(serde::Serialize)]
struct View {
    items: Vec<Entry>,
    paused: bool,
    max: usize,
}

#[tauri::command]
fn list(store: tauri::State<'_, Store>) -> View {
    match store.0.lock() {
        Ok(h) => View { items: h.items.iter().cloned().collect(), paused: h.paused, max: h.max },
        Err(_) => View { items: Vec::new(), paused: false, max: 50 },
    }
}

/// Puts an entry back on the clipboard and moves it to the top.
#[tauri::command]
fn use_entry(id: u64, store: tauri::State<'_, Store>, clip: tauri::State<'_, Clip>) -> Result<(), String> {
    let text = {
        let mut h = store.0.lock().map_err(|_| "busy")?;
        let text = h.items.iter().find(|e| e.id == id).map(|e| e.text.clone()).ok_or("gone")?;
        h.add(&text, now_ms());
        h.ours = Some(text.clone());
        text
    };
    let mut slot = clip.0.lock().map_err(|_| "busy")?;
    if slot.is_none() {
        *slot = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
    }
    slot.as_mut().expect("just set").set_text(text).map_err(|e| e.to_string())
}

#[tauri::command]
fn remove(id: u64, store: tauri::State<'_, Store>) {
    if let Ok(mut h) = store.0.lock() {
        h.remove(id);
    }
}

#[tauri::command]
fn clear(store: tauri::State<'_, Store>) {
    if let Ok(mut h) = store.0.lock() {
        h.items.clear();
    }
}

#[tauri::command]
fn set_paused(paused: bool, store: tauri::State<'_, Store>) {
    if let Ok(mut h) = store.0.lock() {
        h.paused = paused;
    }
}

#[tauri::command]
fn set_max(max: usize, store: tauri::State<'_, Store>) {
    if let Ok(mut h) = store.0.lock() {
        h.set_max(max);
    }
}

/// The app's own clipboard handle, kept alive (on Linux the copied text lives as long as it).
#[derive(Default)]
struct Clip(Mutex<Option<arboard::Clipboard>>);

struct TrayText {
    open: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
}

#[tauri::command]
fn set_lang(lang: String, tray: tauri::State<'_, TrayText>) {
    let el = lang == "el";
    let _ = tray.open.set_text(if el { "Άνοιγμα (Ctrl+Alt+V)" } else { "Open (Ctrl+Alt+V)" });
    let _ = tray.quit.set_text(if el { "Έξοδος" } else { "Quit" });
}

#[tauri::command]
fn hide(app: AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

fn show_main(app: &AppHandle, summoned: bool) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        if summoned {
            let _ = app.emit_to("main", "summoned", ());
        }
    }
}

fn hotkey() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyV)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let store = Store::default();
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state == ShortcutState::Pressed && *shortcut == hotkey() {
                        show_main(app, true);
                    }
                })
                .build(),
        )
        .manage(store.clone())
        .manage(Clip::default())
        .setup(move |app| {
            let open = MenuItem::with_id(app, "open", "Open (Ctrl+Alt+V)", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            let mut tray = TrayIconBuilder::with_id("main")
                .tooltip("Soffitta Clipboard history")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "open" => show_main(app, false),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show_main(tray.app_handle(), false);
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;
            app.manage(TrayText { open, quit });
            // Another app may own the key; the tray and the window still work then.
            let _ = app.global_shortcut().register(hotkey());
            let handle = app.handle().clone();
            std::thread::spawn(move || watch(handle, store));
            Ok(())
        })
        .on_window_event(|w, e| {
            // Closing the window keeps the history in the tray.
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                if w.label() == "main" {
                    api.prevent_close();
                    let _ = w.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            list,
            use_entry,
            remove,
            clear,
            set_paused,
            set_max,
            set_lang,
            hide,
            quit,
            settings::load_settings,
            settings::save_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Clipboard history");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_no_doubles_capped() {
        let mut h = History::default();
        h.set_max(10);
        for i in 0..15 {
            assert!(h.add(&format!("item {i}"), i as f64));
        }
        assert_eq!(h.items.len(), 10);
        assert_eq!(h.items[0].text, "item 14");
        // The same text again at the top: no change.
        assert!(!h.add("item 14", 99.0));
        // An older one copied again moves to the top, same id.
        let id = h.items[5].id;
        assert!(h.add("item 9", 100.0));
        assert_eq!(h.items[0].id, id);
        assert_eq!(h.items.len(), 10);
    }

    #[test]
    fn skips_empty_and_huge() {
        let mut h = History::default();
        assert!(!h.add("   \n", 0.0));
        assert!(!h.add(&"x".repeat(MAX_TEXT + 1), 0.0));
        assert!(h.items.is_empty());
    }

    #[test]
    fn remove_and_limits() {
        let mut h = History::default();
        h.add("a", 0.0);
        h.add("b", 0.0);
        let id = h.items[1].id;
        h.remove(id);
        assert_eq!(h.items.len(), 1);
        h.set_max(1000);
        assert_eq!(h.max, 200);
        h.set_max(0);
        assert_eq!(h.max, 10);
    }
}
