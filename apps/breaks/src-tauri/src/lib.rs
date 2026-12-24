//! Soffitta Break reminder: rest your eyes (20-20-20) and stand up, counted only while you use
//! the computer. It lives in the tray; closing the window keeps it running.
//!
//! Shared spec with orOS: Claude/Κοινό/shared/soffitta-oros/breaks.md. The timing rules are
//! orOS's own `breaks-core.js` (ui/vendor, unchanged). Rust only says, every few seconds,
//! whether the person is using the computer (the OS idle time) and whether now is a bad
//! moment (full screen, presentation, Do Not Disturb), and shows the small reminder card.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

/// Input in the last minute = in use (breaks-core ACTIVE).
const ACTIVE_MS: u64 = 60_000;
/// How often the idle time is read.
const SAMPLE_EVERY: Duration = Duration::from_secs(10);
/// Samples kept until the window reads them (about 3 hours).
const SAMPLES_MAX: usize = 1100;

const CARD_W: f64 = 400.0;
const CARD_H: f64 = 200.0;
const CARD_MARGIN: f64 = 16.0;

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0)
}

// ---------- idle time and quiet moments, per OS ----------

#[cfg(windows)]
mod os {
    pub struct Probe;
    impl Probe {
        pub fn new() -> Self {
            Probe
        }
        /// Milliseconds since the last keyboard or mouse input.
        pub fn idle_ms(&self) -> Option<u64> {
            use windows_sys::Win32::System::SystemInformation::GetTickCount;
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
            let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
            if unsafe { GetLastInputInfo(&mut info) } == 0 {
                return None;
            }
            Some(unsafe { GetTickCount() }.wrapping_sub(info.dwTime) as u64)
        }
        /// Full screen (a game, a video), a presentation, Focus / quiet hours, or locked.
        pub fn quiet(&self) -> bool {
            use windows_sys::Win32::UI::Shell::{
                SHQueryUserNotificationState, QUNS_BUSY, QUNS_NOT_PRESENT, QUNS_PRESENTATION_MODE, QUNS_QUIET_TIME,
                QUNS_RUNNING_D3D_FULL_SCREEN,
            };
            let mut state = 0;
            if unsafe { SHQueryUserNotificationState(&mut state) } != 0 {
                return false;
            }
            matches!(
                state,
                QUNS_NOT_PRESENT | QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE | QUNS_QUIET_TIME
            )
        }
    }
}

#[cfg(target_os = "macos")]
mod os {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state: i32, event: u32) -> f64;
    }
    /// kCGEventSourceStateCombinedSessionState, kCGAnyInputEventType.
    const COMBINED: i32 = 0;
    const ANY_INPUT: u32 = u32::MAX;

    pub struct Probe;
    impl Probe {
        pub fn new() -> Self {
            Probe
        }
        pub fn idle_ms(&self) -> Option<u64> {
            let s = unsafe { CGEventSourceSecondsSinceLastEventType(COMBINED, ANY_INPUT) };
            if s.is_finite() && s >= 0.0 {
                Some((s * 1000.0) as u64)
            } else {
                None
            }
        }
        /// A window of another app covers a whole display: a full-screen app, video or slides.
        pub fn quiet(&self) -> bool {
            full_screen()
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    }

    type Ref = *const std::ffi::c_void;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> Ref;
        fn CGGetActiveDisplayList(max: u32, displays: *mut u32, count: *mut u32) -> i32;
        fn CGDisplayBounds(display: u32) -> Rect;
        fn CGRectMakeWithDictionaryRepresentation(dict: Ref, rect: *mut Rect) -> bool;
        static kCGWindowLayer: Ref;
        static kCGWindowBounds: Ref;
        static kCGWindowOwnerPID: Ref;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFArrayGetCount(array: Ref) -> isize;
        fn CFArrayGetValueAtIndex(array: Ref, index: isize) -> Ref;
        fn CFDictionaryGetValue(dict: Ref, key: Ref) -> Ref;
        fn CFNumberGetValue(number: Ref, kind: isize, out: *mut std::ffi::c_void) -> bool;
        fn CFRelease(cf: Ref);
    }
    /// kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, kCFNumberSInt32Type.
    const ON_SCREEN: u32 = 1 | 16;
    const SINT32: isize = 3;

    fn number(dict: Ref, key: Ref) -> Option<i32> {
        let n = unsafe { CFDictionaryGetValue(dict, key) };
        let mut out: i32 = 0;
        (!n.is_null() && unsafe { CFNumberGetValue(n, SINT32, &mut out as *mut i32 as *mut _) }).then_some(out)
    }

    /// Window positions and sizes need no screen-recording permission (only titles would).
    fn full_screen() -> bool {
        let mut ids = [0u32; 16];
        let mut count = 0u32;
        if unsafe { CGGetActiveDisplayList(16, ids.as_mut_ptr(), &mut count) } != 0 || count == 0 {
            return false;
        }
        let screens: Vec<Rect> = ids[..count.min(16) as usize].iter().map(|&d| unsafe { CGDisplayBounds(d) }).collect();
        let same = |a: &Rect, b: &Rect| (a.x - b.x).abs() < 1.0 && (a.y - b.y).abs() < 1.0 && (a.w - b.w).abs() < 1.0 && (a.h - b.h).abs() < 1.0;
        let me = std::process::id() as i32;
        let list = unsafe { CGWindowListCopyWindowInfo(ON_SCREEN, 0) };
        if list.is_null() {
            return false;
        }
        let mut found = false;
        for i in 0..unsafe { CFArrayGetCount(list) } {
            let w = unsafe { CFArrayGetValueAtIndex(list, i) };
            // Layer 0 = ordinary app windows (not the menu bar, the Dock or a screen saver).
            if w.is_null() || number(w, unsafe { kCGWindowLayer }) != Some(0) || number(w, unsafe { kCGWindowOwnerPID }) == Some(me) {
                continue;
            }
            let b = unsafe { CFDictionaryGetValue(w, kCGWindowBounds) };
            let mut r = Rect::default();
            if !b.is_null() && unsafe { CGRectMakeWithDictionaryRepresentation(b, &mut r) } && screens.iter().any(|s| same(s, &r)) {
                found = true;
                break;
            }
        }
        unsafe { CFRelease(list) };
        found
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod os {
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, Window};

    /// The active X11 window and the atoms to ask whether it is full screen.
    pub struct X11 {
        conn: x11rb::rust_connection::RustConnection,
        root: Window,
        active: u32,
        state: u32,
        full: u32,
    }

    impl X11 {
        fn open() -> Option<X11> {
            let (conn, n) = x11rb::connect(None).ok()?;
            let root = conn.setup().roots.get(n)?.root;
            let atom = |name: &[u8]| conn.intern_atom(false, name).ok()?.reply().ok().map(|r| r.atom);
            let active = atom(b"_NET_ACTIVE_WINDOW")?;
            let state = atom(b"_NET_WM_STATE")?;
            let full = atom(b"_NET_WM_STATE_FULLSCREEN")?;
            Some(X11 { conn, root, active, state, full })
        }
        /// The window in front is full screen (a video, a presentation, a game).
        fn full_screen(&self) -> bool {
            let win = self
                .conn
                .get_property(false, self.root, self.active, AtomEnum::WINDOW, 0, 1)
                .ok()
                .and_then(|c| c.reply().ok())
                .and_then(|r| r.value32().and_then(|mut v| v.next()));
            let Some(win) = win.filter(|w| *w != 0) else { return false };
            self.conn
                .get_property(false, win, self.state, AtomEnum::ATOM, 0, 32)
                .ok()
                .and_then(|c| c.reply().ok())
                .map(|r| r.value32().map(|mut v| v.any(|a| a == self.full)).unwrap_or(false))
                .unwrap_or(false)
        }
    }

    /// GNOME (Mutter) and KDE / others (org.freedesktop.ScreenSaver) tell the idle time over D-Bus.
    /// X11 (also XWayland windows) tells whether the window in front is full screen.
    pub struct Probe(Option<zbus::blocking::Connection>, Option<X11>);
    impl Probe {
        pub fn new() -> Self {
            Probe(zbus::blocking::Connection::session().ok(), X11::open())
        }
        pub fn idle_ms(&self) -> Option<u64> {
            let conn = self.0.as_ref()?;
            if let Some(ms) = conn
                .call_method(
                    Some("org.gnome.Mutter.IdleMonitor"),
                    "/org/gnome/Mutter/IdleMonitor/Core",
                    Some("org.gnome.Mutter.IdleMonitor"),
                    "GetIdletime",
                    &(),
                )
                .ok()
                .and_then(|m| m.body().deserialize::<u64>().ok())
            {
                return Some(ms);
            }
            // KDE answers in milliseconds.
            conn.call_method(
                Some("org.freedesktop.ScreenSaver"),
                "/org/freedesktop/ScreenSaver",
                Some("org.freedesktop.ScreenSaver"),
                "GetSessionIdleTime",
                &(),
            )
            .ok()
            .and_then(|m| m.body().deserialize::<u32>().ok())
            .map(u64::from)
        }
        /// The screen saver or the lock screen is on, or the window in front is full screen.
        pub fn quiet(&self) -> bool {
            if self.1.as_ref().map(|x| x.full_screen()).unwrap_or(false) {
                return true;
            }
            let Some(conn) = self.0.as_ref() else { return false };
            conn.call_method(
                Some("org.freedesktop.ScreenSaver"),
                "/org/freedesktop/ScreenSaver",
                Some("org.freedesktop.ScreenSaver"),
                "GetActive",
                &(),
            )
            .ok()
            .and_then(|m| m.body().deserialize::<bool>().ok())
            .unwrap_or(false)
        }
    }
}

/// In use: input in the last minute. Where the idle time cannot be read, the time the app
/// runs counts as use (a reminder too many rather than none).
fn in_use(idle: Option<u64>) -> bool {
    idle.map(|ms| ms < ACTIVE_MS).unwrap_or(true)
}

#[derive(Default)]
struct Shared {
    /// (time in ms, in use) every SAMPLE_EVERY, read and cleared by the window.
    samples: Vec<(f64, bool)>,
    quiet: bool,
}

#[derive(Clone, Default)]
struct Samples(Arc<Mutex<Shared>>);

fn sample_forever(store: Samples) {
    let probe = os::Probe::new();
    loop {
        let active = in_use(probe.idle_ms());
        let quiet = probe.quiet();
        if let Ok(mut s) = store.0.lock() {
            s.samples.push((now_ms(), active));
            if s.samples.len() > SAMPLES_MAX {
                let extra = s.samples.len() - SAMPLES_MAX;
                s.samples.drain(..extra);
            }
            s.quiet = quiet;
        }
        std::thread::sleep(SAMPLE_EVERY);
    }
}

#[derive(serde::Serialize)]
struct Tick {
    samples: Vec<(f64, bool)>,
    quiet: bool,
}

/// Everything sampled since the last call, in order, for breaks-core's step().
#[tauri::command]
fn samples(store: tauri::State<'_, Samples>) -> Tick {
    match store.0.lock() {
        Ok(mut s) => Tick { samples: std::mem::take(&mut s.samples), quiet: s.quiet },
        Err(_) => Tick { samples: Vec::new(), quiet: false },
    }
}

// ---------- the reminder card ----------

/// Bottom right of the work area (above the taskbar / dock), in logical pixels.
fn card_position(area_x: f64, area_y: f64, area_w: f64, area_h: f64) -> (f64, f64) {
    let x = area_x + (area_w - CARD_W - CARD_MARGIN).max(0.0);
    let y = area_y + (area_h - CARD_H - CARD_MARGIN).max(0.0);
    (x, y)
}

fn valid_kind(kind: &str) -> bool {
    kind == "eyes" || kind == "stand"
}

/// Shows the small card. It takes no focus and blocks nothing. Async: on Windows a window made
/// from a synchronous command waits on the thread that has to draw it, and everything stops.
#[tauri::command]
async fn show_card(app: tauri::AppHandle, kind: String, lang: String, every: u32) -> Result<(), String> {
    if !valid_kind(&kind) || ![30, 45, 60].contains(&every) {
        return Err("bad reminder".into());
    }
    if app.get_webview_window("card").is_some() {
        return Ok(());
    }
    let lang = if lang == "el" { "el" } else { "en" };
    let url = format!("card.html?k={kind}&l={lang}&m={every}");
    let mut b = WebviewWindowBuilder::new(&app, "card", WebviewUrl::App(url.into()))
        .title(if lang == "el" { "Διάλειμμα" } else { "Break" })
        .inner_size(CARD_W, CARD_H)
        .resizable(false)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .theme(window::chosen_theme(&app))
        .visible(true);
    if let Ok(Some(m)) = app.primary_monitor() {
        let scale = m.scale_factor();
        let area = m.work_area();
        let (x, y) = card_position(
            area.position.x as f64 / scale,
            area.position.y as f64 / scale,
            area.size.width as f64 / scale,
            area.size.height as f64 / scale,
        );
        b = b.position(x, y);
    } else {
        b = b.center();
    }
    b.build().map(|_| ()).map_err(|e| e.to_string())
}

/// Hides the card unanswered (a quiet moment began).
#[tauri::command]
fn hide_card(app: tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("card") {
        let _ = w.close();
    }
}

/// The card's answer ("done", "skip", "later"), passed to the main window.
#[tauri::command]
fn answer(app: tauri::AppHandle, kind: String, what: String) -> Result<(), String> {
    if !valid_kind(&kind) || !["done", "skip", "later"].contains(&what.as_str()) {
        return Err("bad answer".into());
    }
    app.emit_to("main", "answer", serde_json::json!({ "kind": kind, "what": what })).map_err(|e| e.to_string())?;
    hide_card(app);
    Ok(())
}

// ---------- tray ----------

struct TrayText {
    pause: MenuItem<tauri::Wry>,
    open: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
}

#[tauri::command]
fn set_lang(lang: String, tray: tauri::State<'_, TrayText>) {
    let el = lang == "el";
    let _ = tray.open.set_text(if el { "Άνοιγμα" } else { "Open" });
    let _ = tray.quit.set_text(if el { "Έξοδος" } else { "Quit" });
}

/// The window sets the pause item's label ("Pause for 1 hour" / "Resume reminders").
#[tauri::command]
fn set_pause_label(text: String, tray: tauri::State<'_, TrayText>) {
    let _ = tray.pause.set_text(text.chars().take(60).collect::<String>());
}

#[tauri::command]
fn quit(app: tauri::AppHandle) {
    app.exit(0);
}

fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

// ---------- portable settings ----------

/// Portable: settings live in a small JSON file next to the app.
const SETTINGS_FILE: &str = "soffitta-breaks.json";
const SETTINGS_MAX: usize = 4096;

fn portable_dir() -> Option<PathBuf> {
    if let Some(appimage) = std::env::var_os("APPIMAGE") {
        return Path::new(&appimage).parent().map(|p| p.to_path_buf());
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.to_path_buf();
    if dir.ends_with("Contents/MacOS") {
        return dir.parent()?.parent()?.parent().map(|p| p.to_path_buf());
    }
    Some(dir)
}

/// The settings file, for the window's size, place and text size.
fn settings_path() -> Option<std::path::PathBuf> {
    portable_dir().map(|d| d.join(SETTINGS_FILE))
}

#[tauri::command]
fn load_settings() -> Option<String> {
    let text = std::fs::read_to_string(portable_dir()?.join(SETTINGS_FILE)).ok()?;
    if text.len() > SETTINGS_MAX {
        return None;
    }
    serde_json::from_str::<serde_json::Value>(&text).ok()?;
    Some(text)
}

#[tauri::command]
fn save_settings(json: String) -> Result<(), String> {
    if json.len() > SETTINGS_MAX {
        return Err("too large".into());
    }
    serde_json::from_str::<serde_json::Value>(&json).map_err(|e| e.to_string())?;
    let path = portable_dir().ok_or("no folder")?.join(SETTINGS_FILE);
    std::fs::write(&path, crate::window::carry(&path, &json)).map_err(|e| e.to_string())
}

mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let store = Samples::default();
    let sampler = store.clone();
    std::thread::spawn(move || sample_forever(sampler));
    tauri::Builder::default()
        .manage(store)
        .setup(|app| {
            window::setup(app.handle(), settings_path());
            let pause = MenuItem::with_id(app, "pause", "Pause for 1 hour", true, None::<&str>)?;
            let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&pause, &open, &quit])?;
            let mut tray = TrayIconBuilder::with_id("main")
                .tooltip("Soffitta Break reminder")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "pause" => {
                        let _ = app.emit_to("main", "tray-pause", ());
                    }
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
            app.manage(TrayText { pause, open, quit });
            Ok(())
        })
        .on_window_event(|w, e| {
            // Closing the window keeps the reminders running in the tray.
            match e {
                tauri::WindowEvent::CloseRequested { api, .. } if w.label() == "main" => {
                    api.prevent_close();
                    let _ = w.hide();
                }
                // However the card went away, the main window may show it again when due.
                tauri::WindowEvent::Destroyed if w.label() == "card" => {
                    let _ = w.app_handle().emit_to("main", "card-closed", ());
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            window::win_ready,
            window::win_zoom,
            window::win_theme,
            window::report_problem,
            samples,
            show_card,
            hide_card,
            answer,
            set_lang,
            set_pause_label,
            quit,
            load_settings,
            save_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Break reminder");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_use_needs_input_in_the_last_minute() {
        assert!(in_use(Some(0)));
        assert!(in_use(Some(59_999)));
        assert!(!in_use(Some(60_000)));
        // Unknown idle time: the running time counts as use.
        assert!(in_use(None));
    }

    #[test]
    fn card_sits_bottom_right_inside_the_work_area() {
        let (x, y) = card_position(0.0, 0.0, 1920.0, 1040.0);
        assert_eq!((x, y), (1920.0 - CARD_W - CARD_MARGIN, 1040.0 - CARD_H - CARD_MARGIN));
        // Second monitor to the left, taskbar on top.
        let (x, y) = card_position(-1280.0, 40.0, 1280.0, 984.0);
        assert!(x >= -1280.0 && x + CARD_W <= 0.0 && y >= 40.0);
        // A tiny screen never pushes it off the top-left.
        assert_eq!(card_position(10.0, 10.0, 100.0, 100.0), (10.0, 10.0));
    }

    #[test]
    fn only_known_reminders_and_answers() {
        assert!(valid_kind("eyes") && valid_kind("stand"));
        assert!(!valid_kind("") && !valid_kind("../x"));
    }

    #[test]
    fn probe_never_panics() {
        let p = os::Probe::new();
        let _ = p.idle_ms();
        let _ = p.quiet();
    }
}
