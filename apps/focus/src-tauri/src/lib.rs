//! Soffitta Focus timer: work in focused parts (25 minutes by default) with short breaks, and a
//! longer break every 4 parts. The timing rules are `focus-core.js` (shared with orOS). Rust
//! keeps the alarm, so the end is on time even when the window is hidden in the tray: it then
//! brings the window back and tells it. The tray shows how much time is left.

mod settings;

use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0)
}

#[derive(Default)]
struct State {
    /// When the running part ends (ms since 1970), or None when stopped.
    at: Option<f64>,
    /// The part's name in the window's language, e.g. "Focus".
    label: String,
    el: bool,
    /// Text last put on the tray, to change it only when needed.
    shown: String,
}

#[derive(Clone, Default)]
struct Alarm(Arc<Mutex<State>>);

/// "Focus · 12 min left" / "Συγκέντρωση · 12′" for the tray.
fn tray_text(label: &str, el: bool, left_ms: Option<f64>) -> (String, String) {
    match left_ms {
        Some(ms) => {
            let min = (ms / 60_000.0).ceil().max(0.0) as u64;
            let tip = if el { format!("{label} · {min}′ ακόμα") } else { format!("{label} · {min} min left") };
            (tip, format!("{min}′"))
        }
        None => (if label.is_empty() { "Soffitta Focus timer".into() } else { label.to_string() }, String::new()),
    }
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn watch(app: AppHandle, alarm: Alarm) {
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let (due, text) = {
            let Ok(mut s) = alarm.0.lock() else { continue };
            let now = now_ms();
            let due = matches!(s.at, Some(at) if now >= at);
            if due {
                s.at = None;
            }
            let (tip, title) = tray_text(&s.label, s.el, s.at.map(|at| at - now));
            let changed = s.shown != tip;
            if changed {
                s.shown = tip.clone();
            }
            (due, changed.then_some((tip, title)))
        };
        if let Some((tip, title)) = text {
            if let Some(tray) = app.tray_by_id("main") {
                let _ = tray.set_tooltip(Some(&tip));
                #[cfg(target_os = "macos")]
                let _ = tray.set_title(if title.is_empty() { None } else { Some(&title) });
                #[cfg(not(target_os = "macos"))]
                let _ = title;
            }
        }
        if due {
            show_main(&app);
            let _ = app.emit_to("main", "due", ());
        }
    }
}

/// Sets (or with `at` = null clears) the alarm, and the tray's text.
#[tauri::command]
fn set_alarm(at: Option<f64>, label: String, lang: String, alarm: tauri::State<'_, Alarm>) -> Result<(), String> {
    if let Some(a) = at {
        if !a.is_finite() || a < now_ms() - 5_000.0 || a > now_ms() + 4.0 * 3_600_000.0 {
            return Err("bad time".into());
        }
    }
    let mut s = alarm.0.lock().map_err(|_| "busy")?;
    s.at = at;
    s.label = label.chars().take(40).collect();
    s.el = lang == "el";
    Ok(())
}

struct TrayText {
    open: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
}

#[tauri::command]
fn set_lang(lang: String, tray: tauri::State<'_, TrayText>) {
    let el = lang == "el";
    let _ = tray.open.set_text(if el { "Άνοιγμα" } else { "Open" });
    let _ = tray.quit.set_text(if el { "Έξοδος" } else { "Quit" });
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let alarm = Alarm::default();
    tauri::Builder::default()
        .manage(alarm.clone())
        .setup(move |app| {
            window::setup(app.handle(), settings::settings_path());
            let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            let mut tray = TrayIconBuilder::with_id("main")
                .tooltip("Soffitta Focus timer")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "open" => show_main(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show_main(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;
            app.manage(TrayText { open, quit });
            let handle = app.handle().clone();
            std::thread::spawn(move || watch(handle, alarm));
            Ok(())
        })
        .on_window_event(|w, e| {
            // Closing the window keeps the timer running in the tray.
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                if w.label() == "main" {
                    api.prevent_close();
                    let _ = w.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![window::win_ready, window::win_zoom, window::win_theme, window::report_problem, set_alarm, set_lang, quit, settings::load_settings, settings::save_settings])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Focus timer");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_text_rounds_up() {
        assert_eq!(tray_text("Focus", false, Some(61_000.0)).0, "Focus · 2 min left");
        assert_eq!(tray_text("Συγκέντρωση", true, Some(60_000.0)), ("Συγκέντρωση · 1′ ακόμα".into(), "1′".into()));
        assert_eq!(tray_text("", false, None).0, "Soffitta Focus timer");
        assert_eq!(tray_text("Paused", false, None).1, "");
    }
}
