//! Soffitta Keep awake: stops the computer (and optionally the screen) from going to sleep.
//!
//! Shared spec with orOS: Claude/Κοινό/shared/soffitta-oros/native-keepawake.md.
//! Every hold is tied to something that ends with the app (a thread, a child process told to
//! watch our pid, or a D-Bus connection / file descriptor), so a crash never leaves the computer
//! unable to sleep. The power plan and settings are never changed.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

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
    std::fs::write(path, json).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(State::default())
        .invoke_handler(tauri::generate_handler![start, stop, load_settings, save_settings])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Keep awake");
}

#[cfg(test)]
mod tests {
    use super::*;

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
