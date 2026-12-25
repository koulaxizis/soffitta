//! Soffitta Keep awake: stops the computer (and optionally the screen) from going to sleep.
//!
//! Shared spec with orOS: Claude/Κοινό/shared/soffitta-oros/native-keepawake.md.
//! Every hold is tied to something that ends with the app (a thread, a child process told to
//! watch our pid, or a D-Bus connection / file descriptor), so a crash never leaves the computer
//! unable to sleep. The power plan and settings are never changed.
//!
//! A tray icon turns it on and off with one click (on Linux the click opens its menu, which has
//! the same switch) and shows the time left. The timer itself stays in the window's script.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(all(unix, not(target_os = "macos")))]
const WHO: &str = "Soffitta Keep awake";
#[cfg(all(unix, not(target_os = "macos")))]
const WHY: &str = "Keep awake is on";

/// What is held right now; dropping it lets the computer sleep again.
enum Hold {
    #[cfg(windows)]
    Thread(std::sync::mpsc::Sender<()>, std::thread::JoinHandle<()>),
    #[cfg(target_os = "macos")]
    Child(std::process::Child),
    #[cfg(all(unix, not(target_os = "macos")))]
    Linux {
        /// logind inhibitor: released when this fd closes.
        _fd: Option<zbus::zvariant::OwnedFd>,
        /// org.freedesktop.ScreenSaver cookie and the connection that owns it.
        screen: Option<(zbus::blocking::Connection, u32)>,
    },
}

impl Hold {
    fn release(self) {
        match self {
            #[cfg(windows)]
            Hold::Thread(tx, handle) => {
                let _ = tx.send(());
                let _ = handle.join();
            }
            #[cfg(target_os = "macos")]
            Hold::Child(mut child) => {
                let _ = child.kill();
                let _ = child.wait();
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            Hold::Linux { _fd, screen } => {
                if let Some((conn, cookie)) = screen {
                    let _ = conn.call_method(
                        Some("org.freedesktop.ScreenSaver"),
                        "/org/freedesktop/ScreenSaver",
                        Some("org.freedesktop.ScreenSaver"),
                        "UnInhibit",
                        &(cookie,),
                    );
                }
                // _fd drops here.
            }
        }
    }
}

#[derive(serde::Serialize)]
struct Started {
    /// false when the screen part could not be held here (e.g. some Wayland desktops).
    screen_held: bool,
}

#[cfg(windows)]
fn hold(screen: bool) -> Result<(Hold, bool), String> {
    use windows_sys::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED};
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let (ok_tx, ok_rx) = std::sync::mpsc::channel::<bool>();
    // The state belongs to this thread; it lasts while the thread waits.
    let handle = std::thread::spawn(move || {
        let mut flags = ES_CONTINUOUS | ES_SYSTEM_REQUIRED;
        if screen {
            flags |= ES_DISPLAY_REQUIRED;
        }
        let prev = unsafe { SetThreadExecutionState(flags) };
        let _ = ok_tx.send(prev != 0);
        let _ = rx.recv();
        unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
    });
    if ok_rx.recv().unwrap_or(false) {
        Ok((Hold::Thread(tx, handle), screen))
    } else {
        let _ = tx.send(());
        let _ = handle.join();
        Err("SetThreadExecutionState failed".into())
    }
}

#[cfg(target_os = "macos")]
fn hold(screen: bool) -> Result<(Hold, bool), String> {
    // -w: caffeinate ends by itself when this app ends.
    let pid = std::process::id().to_string();
    let mut args = vec!["-i"];
    if screen {
        args.push("-d");
    }
    args.extend(["-w", pid.as_str()]);
    let child = std::process::Command::new("/usr/bin/caffeinate").args(&args).spawn().map_err(|e| e.to_string())?;
    Ok((Hold::Child(child), screen))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn hold(screen: bool) -> Result<(Hold, bool), String> {
    let what = if screen { "idle:sleep" } else { "sleep" };
    let fd = zbus::blocking::Connection::system().ok().and_then(|sys| {
        sys.call_method(
            Some("org.freedesktop.login1"),
            "/org/freedesktop/login1",
            Some("org.freedesktop.login1.Manager"),
            "Inhibit",
            &(what, WHO, WHY, "block"),
        )
        .ok()?
        .body()
        .deserialize::<zbus::zvariant::OwnedFd>()
        .ok()
    });
    let screen_hold = if screen {
        zbus::blocking::Connection::session().ok().and_then(|conn| {
            let cookie = conn
                .call_method(
                    Some("org.freedesktop.ScreenSaver"),
                    "/org/freedesktop/ScreenSaver",
                    Some("org.freedesktop.ScreenSaver"),
                    "Inhibit",
                    &(WHO, WHY),
                )
                .ok()?
                .body()
                .deserialize::<u32>()
                .ok()?;
            Some((conn, cookie))
        })
    } else {
        None
    };
    if fd.is_none() && screen_hold.is_none() {
        return Err("no inhibitor service".into());
    }
    let screen_held = !screen || screen_hold.is_some();
    Ok((Hold::Linux { _fd: fd, screen: screen_hold }, screen_held))
}

#[derive(Default)]
struct State(Mutex<Option<Hold>>);

/// True only when the computer is sure to be running on its battery (unplugged). A desktop, or a
/// system that cannot tell, answers false, so "only while plugged in" never stops it there.
#[tauri::command]
fn on_battery() -> bool {
    on_battery_now()
}

#[cfg(windows)]
fn on_battery_now() -> bool {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    // ACLineStatus: 0 = on battery, 1 = plugged in, 255 = unknown.
    let ok = unsafe { GetSystemPowerStatus(&mut s) };
    ok != 0 && s.ACLineStatus == 0
}

#[cfg(target_os = "macos")]
fn on_battery_now() -> bool {
    std::process::Command::new("/usr/bin/pmset")
        .args(["-g", "batt"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("'Battery Power'"))
        .unwrap_or(false)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn on_battery_now() -> bool {
    let Ok(rd) = std::fs::read_dir("/sys/class/power_supply") else { return false };
    let read = |p: &std::path::Path, f: &str| std::fs::read_to_string(p.join(f)).map(|s| s.trim().to_string()).unwrap_or_default();
    let mut discharging = false;
    for e in rd.flatten() {
        let p = e.path();
        let kind = read(&p, "type");
        if kind == "Mains" && read(&p, "online") == "1" {
            return false;
        }
        if kind == "Battery" && read(&p, "scope") != "Device" && read(&p, "status") == "Discharging" {
            discharging = true;
        }
    }
    discharging
}

#[tauri::command]
fn start(screen: bool, state: tauri::State<'_, State>) -> Result<Started, String> {
    let mut slot = state.0.lock().map_err(|_| "busy")?;
    if let Some(old) = slot.take() {
        old.release();
    }
    let (h, screen_held) = hold(screen)?;
    *slot = Some(h);
    Ok(Started { screen_held })
}

#[tauri::command]
fn stop(state: tauri::State<'_, State>) {
    if let Ok(mut slot) = state.0.lock() {
        if let Some(h) = slot.take() {
            h.release();
        }
    }
}

/// Portable: settings live in a small JSON file next to the app.
const SETTINGS_FILE: &str = "soffitta-awake.json";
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
    if chain::active() {
        return Ok(()); // a chain step never replaces the person's own settings
    }
    if json.len() > SETTINGS_MAX {
        return Err("too large".into());
    }
    serde_json::from_str::<serde_json::Value>(&json).map_err(|e| e.to_string())?;
    let path = portable_dir().ok_or("no folder")?.join(SETTINGS_FILE);
    std::fs::write(&path, crate::window::carry(&path, &json)).map_err(|e| e.to_string())
}

// ---------- tray ----------

struct TrayItems {
    toggle: MenuItem<tauri::Wry>,
    open: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// The window tells the tray what to show: the switch's label, the tooltip and (macOS menu bar,
/// Linux panel) a short text such as "42′" next to the icon.
#[tauri::command]
fn tray_state(toggle: String, tooltip: String, short: String, open: String, quit: String, app: AppHandle, items: tauri::State<'_, TrayItems>) {
    let cut = |s: String| s.chars().take(80).collect::<String>();
    let _ = items.toggle.set_text(cut(toggle));
    let _ = items.open.set_text(cut(open));
    let _ = items.quit.set_text(cut(quit));
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_tooltip(Some(cut(tooltip)));
        let short = cut(short);
        let _ = tray.set_title(if short.is_empty() { None } else { Some(short) });
    }
}

fn holding(app: &AppHandle) -> bool {
    app.state::<State>().0.lock().map(|g| g.is_some()).unwrap_or(false)
}

mod chain;
mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(State::default())
        .setup(|app| {
            window::setup(app.handle(), settings_path());
            chain::setup(app.handle());
            let toggle = MenuItem::with_id(app, "toggle", "Start", true, None::<&str>)?;
            let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &open, &quit])?;
            let mut tray = TrayIconBuilder::with_id("main")
                .tooltip("Soffitta Keep awake")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "toggle" => {
                        let _ = app.emit_to("main", "tray-toggle", ());
                    }
                    "open" => show_main(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        let _ = tray.app_handle().emit_to("main", "tray-toggle", ());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;
            app.manage(TrayItems { toggle, open, quit });
            Ok(())
        })
        .on_window_event(|w, e| {
            // While it keeps the computer awake, closing the window keeps it going in the tray.
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                if w.label() == "main" && holding(w.app_handle()) {
                    api.prevent_close();
                    let _ = w.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![window::win_ready, window::win_zoom, window::win_theme, window::report_problem, on_battery, start, stop, tray_state, load_settings, save_settings, chain::chain_step, chain::chain_done])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Keep awake");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_power_source_can_be_asked() {
        let _ = on_battery();
    }

    /// Holding and releasing must not panic, even where no inhibitor service exists (CI).
    #[test]
    fn hold_and_release_never_panic() {
        for screen in [false, true] {
            if let Ok((h, _)) = hold(screen) {
                h.release();
            }
        }
    }
}
