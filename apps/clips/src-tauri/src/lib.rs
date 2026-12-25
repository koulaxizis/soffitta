//! Soffitta Clipboard history: keeps the last texts you copied, so you can copy one of them
//! again. It lives in the tray; Ctrl+Alt+V brings the window up.
//!
//! Privacy: the history is kept in memory only and is gone when the app quits. The one exception
//! is what the person pins: pinned texts stay on top, are never dropped, and are saved in the
//! settings file next to the app so they come back next time; unpinning removes them from it.
//! On Windows and macOS, copies that password managers mark as private are skipped.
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
/// Pinned texts: at most this many, each at most PIN_TEXT bytes (they are saved).
const MAX_PINS: usize = 20;
const PIN_TEXT: usize = 4000;

#[derive(Clone, serde::Serialize, Debug, PartialEq)]
struct Entry {
    id: u64,
    text: String,
    at: f64,
    pinned: bool,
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
                let e = Entry { id: self.next, text: text.to_string(), at, pinned: false };
                self.next += 1;
                e
            }
        };
        self.items.push_front(entry);
        self.trim();
        true
    }

    /// Keeps at most `max` unpinned entries (the oldest go); pinned ones always stay.
    fn trim(&mut self) {
        let mut unpinned = self.items.iter().filter(|e| !e.pinned).count();
        while unpinned > self.max {
            match self.items.iter().rposition(|e| !e.pinned) {
                Some(i) => {
                    self.items.remove(i);
                    unpinned -= 1;
                }
                None => break,
            }
        }
    }

    fn remove(&mut self, id: u64) {
        self.items.retain(|e| e.id != id);
    }

    fn set_max(&mut self, max: usize) {
        self.max = max.clamp(10, 200);
        self.trim();
    }

    /// Pin or unpin. Pinning is refused past MAX_PINS or for a text too long to save.
    fn pin(&mut self, id: u64, on: bool) -> Result<(), String> {
        let pins = self.items.iter().filter(|e| e.pinned).count();
        let e = self.items.iter_mut().find(|e| e.id == id).ok_or("gone")?;
        if on && !e.pinned && (pins >= MAX_PINS || e.text.len() > PIN_TEXT) {
            return Err("too many".into());
        }
        e.pinned = on;
        self.trim();
        Ok(())
    }

    /// Empties the history but keeps what is pinned.
    fn clear(&mut self) {
        self.items.retain(|e| e.pinned);
    }

    /// Pinned texts from the settings file, at start.
    fn restore_pins(&mut self, texts: &[String]) {
        for text in texts.iter().take(MAX_PINS) {
            if text.trim().is_empty() || text.len() > PIN_TEXT || self.items.iter().any(|e| &e.text == text) {
                continue;
            }
            self.items.push_back(Entry { id: self.next, text: text.clone(), at: 0.0, pinned: true });
            self.next += 1;
        }
    }

    /// Pinned first (in their order), then the rest, newest first.
    fn view(&self) -> Vec<Entry> {
        let mut v: Vec<Entry> = self.items.iter().filter(|e| e.pinned).cloned().collect();
        v.extend(self.items.iter().filter(|e| !e.pinned).cloned());
        v
    }
}

#[derive(Clone, Default)]
struct Store(Arc<Mutex<History>>);

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0)
}

/// Windows: password managers and others mark private copies. "ExcludeClipboardContentFromMonitorProcessing"
/// and "Clipboard Viewer Ignore" by being there; "CanIncludeInClipboardHistory" and
/// "CanUploadToCloudClipboard" (what Soffitta Password generator and Windows' own history use)
/// when they hold 0. If such a value cannot be read, the copy counts as private.
#[cfg(windows)]
fn private_copy() -> bool {
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW};
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    let format = |name: &str| {
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let f = unsafe { RegisterClipboardFormatW(wide.as_ptr()) };
        (f != 0 && unsafe { IsClipboardFormatAvailable(f) } != 0).then_some(f)
    };
    if ["ExcludeClipboardContentFromMonitorProcessing", "Clipboard Viewer Ignore"].iter().any(|n| format(n).is_some()) {
        return true;
    }
    let flags: Vec<u32> = ["CanIncludeInClipboardHistory", "CanUploadToCloudClipboard"].iter().filter_map(|n| format(n)).collect();
    if flags.is_empty() {
        return false;
    }
    let mut opened = false;
    for _ in 0..5 {
        if unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 {
            opened = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    if !opened {
        return true;
    }
    let private = flags.iter().any(|&f| unsafe {
        let h = GetClipboardData(f);
        if h.is_null() {
            return true;
        }
        if GlobalSize(h) < 4 {
            return true;
        }
        let p = GlobalLock(h) as *const u32;
        if p.is_null() {
            return true;
        }
        let v = std::ptr::read_unaligned(p);
        GlobalUnlock(h);
        v == 0
    });
    unsafe { CloseClipboard() };
    private
}

/// macOS: password managers (1Password, Bitwarden, KeePassXC…) add the
/// "org.nspasteboard.ConcealedType" (or "TransientType") marker to what they copy.
#[cfg(target_os = "macos")]
fn private_copy() -> bool {
    use std::ffi::{c_char, c_void};
    type Id = *mut c_void;
    #[link(name = "AppKit", kind = "framework")]
    extern "C" {}
    extern "C" {
        fn objc_getClass(name: *const c_char) -> Id;
        fn sel_registerName(name: *const c_char) -> Id;
        fn objc_msgSend();
        fn objc_autoreleasePoolPush() -> *mut c_void;
        fn objc_autoreleasePoolPop(pool: *mut c_void);
    }
    unsafe {
        let send0: extern "C" fn(Id, Id) -> Id = std::mem::transmute(objc_msgSend as *const ());
        let send_str: extern "C" fn(Id, Id, *const c_char) -> Id = std::mem::transmute(objc_msgSend as *const ());
        let send_has: extern "C" fn(Id, Id, Id) -> i8 = std::mem::transmute(objc_msgSend as *const ());
        let pool = objc_autoreleasePoolPush();
        let pb = send0(objc_getClass(c"NSPasteboard".as_ptr()), sel_registerName(c"generalPasteboard".as_ptr()));
        let types = if pb.is_null() { std::ptr::null_mut() } else { send0(pb, sel_registerName(c"types".as_ptr())) };
        let mut private = false;
        if !types.is_null() {
            let ns_string = objc_getClass(c"NSString".as_ptr());
            let make = sel_registerName(c"stringWithUTF8String:".as_ptr());
            let has = sel_registerName(c"containsObject:".as_ptr());
            for marker in [c"org.nspasteboard.ConcealedType", c"org.nspasteboard.TransientType"] {
                let s = send_str(ns_string, make, marker.as_ptr());
                if !s.is_null() && send_has(types, has, s) != 0 {
                    private = true;
                    break;
                }
            }
        }
        objc_autoreleasePoolPop(pool);
        private
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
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
        Ok(h) => View { items: h.view(), paused: h.paused, max: h.max },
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
        h.clear();
    }
}

#[tauri::command]
fn pin(id: u64, on: bool, store: tauri::State<'_, Store>) -> Result<(), String> {
    store.0.lock().map_err(|_| "busy")?.pin(id, on)
}

#[tauri::command]
fn restore_pins(texts: Vec<String>, store: tauri::State<'_, Store>) {
    if let Ok(mut h) = store.0.lock() {
        h.restore_pins(&texts);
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

mod window;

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
            window::setup(app.handle(), settings::settings_path());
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
            window::win_ready,
            window::win_zoom,
            window::win_theme,
            window::report_problem,
            list,
            use_entry,
            remove,
            clear,
            pin,
            restore_pins,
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
    fn pins_stay_on_top_and_survive_trim_and_clear() {
        let mut h = History::default();
        h.set_max(10);
        h.add("keep me", 0.0);
        let id = h.items[0].id;
        h.pin(id, true).unwrap();
        for i in 0..20 {
            h.add(&format!("x{i}"), i as f64);
        }
        assert_eq!(h.items.len(), 11);
        assert_eq!(h.view()[0].text, "keep me");
        h.clear();
        assert_eq!(h.items.len(), 1);
        h.pin(id, false).unwrap();
        h.clear();
        assert!(h.items.is_empty());
    }

    #[test]
    fn pins_are_limited_and_restored_once() {
        let mut h = History::default();
        let texts: Vec<String> = (0..30).map(|i| format!("p{i}")).collect();
        h.restore_pins(&texts);
        h.restore_pins(&texts);
        assert_eq!(h.items.len(), MAX_PINS);
        h.add("one more", 1.0);
        let id = h.items[0].id;
        assert!(h.pin(id, true).is_err());
        h.add(&"y".repeat(PIN_TEXT + 1), 2.0);
        let big = h.items[0].id;
        let p = h.items.iter().find(|e| e.pinned).unwrap().id;
        h.pin(p, false).unwrap();
        // A free place now, but the text is too long to save.
        assert!(h.pin(big, true).is_err());
        assert!(h.pin(id, true).is_ok());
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
