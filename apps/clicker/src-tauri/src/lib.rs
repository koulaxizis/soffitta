//! Soffitta Auto-clicker: clicks at a set pace, where the pointer is or at a fixed point.
//! F6 (or another F key chosen in the window) starts and stops it from anywhere; while it clicks,
//! Esc stops it from anywhere too.
//! All values from the window are checked here.

use enigo::{Button, Coordinate, Direction, Enigo, Mouse, Settings};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut, ShortcutState};

const MIN_INTERVAL_MS: u64 = 20;
const MAX_INTERVAL_MS: u64 = 3_600_000;
const MAX_COUNT: u32 = 1_000_000;
const MAX_DELAY_MS: u64 = 10_000;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Config {
    interval_ms: u64,
    button: String,
    double: bool,
    /// 0 = until stopped.
    count: u32,
    point: Option<(i32, i32)>,
}

impl Default for Config {
    fn default() -> Self {
        Config { interval_ms: 1000, button: "left".into(), double: false, count: 0, point: None }
    }
}

impl Config {
    fn checked(mut self) -> Result<Config, String> {
        if !matches!(self.button.as_str(), "left" | "right" | "middle") {
            return Err("unknown button".into());
        }
        self.interval_ms = self.interval_ms.clamp(MIN_INTERVAL_MS, MAX_INTERVAL_MS);
        self.count = self.count.min(MAX_COUNT);
        Ok(self)
    }
    fn enigo_button(&self) -> Button {
        match self.button.as_str() {
            "right" => Button::Right,
            "middle" => Button::Middle,
            _ => Button::Left,
        }
    }
}

#[derive(Default)]
struct Clicker {
    running: AtomicBool,
    /// Bumped on every start and stop, so an old run ends even mid-sleep.
    run_id: AtomicU64,
    config: Mutex<Config>,
}

#[derive(Clone, Serialize)]
struct Status {
    running: bool,
    clicks: u64,
    error: Option<String>,
}

fn emit(app: &AppHandle, running: bool, clicks: u64, error: Option<String>) {
    let _ = app.emit("clicker", Status { running, clicks, error });
    sync_esc(app);
}

/// The F key that starts and stops clicking from anywhere (F6 unless changed in the window).
static HOTKEY: Mutex<Code> = Mutex::new(Code::F6);

fn hotkey() -> Shortcut {
    Shortcut::new(None, HOTKEY.lock().map(|c| *c).unwrap_or(Code::F6))
}

/// "F1" … "F12" from the window; anything else is refused.
fn f_key(name: &str) -> Option<Code> {
    Some(match name {
        "F1" => Code::F1,
        "F2" => Code::F2,
        "F3" => Code::F3,
        "F4" => Code::F4,
        "F5" => Code::F5,
        "F6" => Code::F6,
        "F7" => Code::F7,
        "F8" => Code::F8,
        "F9" => Code::F9,
        "F10" => Code::F10,
        "F11" => Code::F11,
        "F12" => Code::F12,
        _ => return None,
    })
}

/// Moves the start/stop key to another F key. Ok(false): another program owns it (the window
/// buttons still work).
#[tauri::command]
fn set_hotkey(key: String, app: AppHandle) -> Result<bool, String> {
    let code = f_key(&key).ok_or("unknown key")?;
    let gs = app.global_shortcut();
    let old = hotkey();
    let new = Shortcut::new(None, code);
    if old != new && gs.is_registered(old) {
        let _ = gs.unregister(old);
    }
    if let Ok(mut c) = HOTKEY.lock() {
        *c = code;
    }
    Ok(gs.is_registered(new) || gs.register(new).is_ok())
}

fn esc() -> Shortcut {
    Shortcut::new(None, Code::Escape)
}
static ESC_LOCK: Mutex<()> = Mutex::new(());

/// Esc is taken from other programs only while clicking. Done on its own thread, so it never
/// waits on the shortcut handler that called it; the lock and the re-read keep it in step.
fn sync_esc(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let _guard = ESC_LOCK.lock();
        let want = app.state::<Arc<Clicker>>().running.load(Ordering::SeqCst);
        let gs = app.global_shortcut();
        let has = gs.is_registered(esc());
        if want && !has {
            let _ = gs.register(esc());
        } else if !want && has {
            let _ = gs.unregister(esc());
        }
    });
}

fn start_run(app: &AppHandle, delay_ms: u64) {
    let c = app.state::<Arc<Clicker>>().inner().clone();
    let cfg = c.config.lock().map(|g| g.clone()).unwrap_or_default();
    let id = c.run_id.fetch_add(1, Ordering::SeqCst) + 1;
    c.running.store(true, Ordering::SeqCst);
    emit(app, true, 0, None);
    let app = app.clone();
    std::thread::spawn(move || {
        let alive = || c.running.load(Ordering::SeqCst) && c.run_id.load(Ordering::SeqCst) == id;
        // Sleep in small steps so Stop and F6 answer at once.
        let wait = |ms: u64| {
            let end = Instant::now() + Duration::from_millis(ms);
            while alive() && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(10.min(ms.max(1))));
            }
        };
        wait(delay_ms.min(MAX_DELAY_MS));
        let mut enigo = match Enigo::new(&Settings::default()) {
            Ok(e) => e,
            Err(e) => {
                if c.run_id.load(Ordering::SeqCst) == id {
                    c.running.store(false, Ordering::SeqCst);
                }
                emit(&app, false, 0, Some(e.to_string()));
                return;
            }
        };
        let button = cfg.enigo_button();
        let mut clicks: u64 = 0;
        let mut last_emit = Instant::now();
        while alive() {
            let result = (|| -> Result<(), enigo::InputError> {
                if let Some((x, y)) = cfg.point {
                    enigo.move_mouse(x, y, Coordinate::Abs)?;
                }
                enigo.button(button, Direction::Click)?;
                if cfg.double {
                    std::thread::sleep(Duration::from_millis(40));
                    enigo.button(button, Direction::Click)?;
                }
                Ok(())
            })();
            if let Err(e) = result {
                if c.run_id.load(Ordering::SeqCst) == id {
                    c.running.store(false, Ordering::SeqCst);
                }
                emit(&app, false, clicks, Some(e.to_string()));
                return;
            }
            clicks += 1;
            if cfg.count > 0 && clicks >= u64::from(cfg.count) {
                break;
            }
            if last_emit.elapsed() >= Duration::from_millis(200) {
                emit(&app, true, clicks, None);
                last_emit = Instant::now();
            }
            wait(cfg.interval_ms);
        }
        if c.run_id.load(Ordering::SeqCst) == id {
            c.running.store(false, Ordering::SeqCst);
            emit(&app, false, clicks, None);
        }
    });
}

fn stop_run(app: &AppHandle) {
    let c = app.state::<Arc<Clicker>>();
    if c.running.swap(false, Ordering::SeqCst) {
        c.run_id.fetch_add(1, Ordering::SeqCst);
        emit(app, false, 0, None);
    }
}

#[tauri::command]
fn set_config(config: Config, clicker: tauri::State<'_, Arc<Clicker>>) -> Result<(), String> {
    let config = config.checked()?;
    *clicker.config.lock().map_err(|_| "busy")? = config;
    Ok(())
}

/// Start after `delay_ms` (the window counts down so the pointer can be moved first).
#[tauri::command]
fn start(delay_ms: u64, app: AppHandle) {
    start_run(&app, delay_ms);
}

#[tauri::command]
fn stop(app: AppHandle) {
    stop_run(&app);
}

/// Waits `delay_ms`, then returns where the pointer is.
#[tauri::command]
async fn pick_point(delay_ms: u64) -> Result<(i32, i32), String> {
    tauri::async_runtime::spawn_blocking(move || {
        std::thread::sleep(Duration::from_millis(delay_ms.min(MAX_DELAY_MS)));
        let enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
        enigo.location().map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Portable: settings live in a small JSON file next to the app.
const SETTINGS_FILE: &str = "soffitta-clicker.json";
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

mod chain;
mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Arc::new(Clicker::default()))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state != ShortcutState::Pressed {
                        return;
                    }
                    if *shortcut == esc() {
                        stop_run(app);
                    } else if *shortcut == hotkey() {
                        if app.state::<Arc<Clicker>>().running.load(Ordering::SeqCst) {
                            stop_run(app);
                        } else {
                            start_run(app, 0);
                        }
                    }
                })
                .build(),
        )
        .setup(|app| {
            window::setup(app.handle(), settings_path());
            chain::setup(app.handle());
            // If another program already owns F6, the buttons in the window still work; the
            // window then moves it to the key saved in the settings (set_hotkey).
            let _ = app.global_shortcut().register(hotkey());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![window::win_ready, window::win_zoom, window::win_theme, window::report_problem, set_config, start, stop, pick_point, set_hotkey, load_settings, save_settings, chain::chain_step, chain::chain_done])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Auto-clicker");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(interval_ms: u64, button: &str, count: u32) -> Config {
        Config { interval_ms, button: button.into(), double: false, count, point: None }
    }

    #[test]
    fn only_f_keys_can_start_it() {
        assert_eq!(f_key("F6"), Some(Code::F6));
        assert_eq!(f_key("F12"), Some(Code::F12));
        assert_eq!(f_key("Escape"), None);
        assert_eq!(f_key("f6"), None);
        assert_eq!(f_key(""), None);
    }

    #[test]
    fn buttons_are_checked() {
        assert!(cfg(100, "left", 0).checked().is_ok());
        assert!(cfg(100, "right", 0).checked().is_ok());
        assert!(cfg(100, "middle", 0).checked().is_ok());
        assert!(cfg(100, "x; rm -rf", 0).checked().is_err());
    }

    #[test]
    fn values_are_kept_in_range() {
        let c = cfg(1, "left", u32::MAX).checked().unwrap();
        assert_eq!(c.interval_ms, MIN_INTERVAL_MS);
        assert_eq!(c.count, MAX_COUNT);
        let c = cfg(u64::MAX, "left", 5).checked().unwrap();
        assert_eq!(c.interval_ms, MAX_INTERVAL_MS);
        assert_eq!(c.count, 5);
    }

    #[test]
    fn config_reads_from_the_window_shape() {
        let c: Config = serde_json::from_str(r#"{"intervalMs":250,"button":"right","double":true,"count":10,"point":[5,7]}"#).unwrap();
        assert_eq!(c, Config { interval_ms: 250, button: "right".into(), double: true, count: 10, point: Some((5, 7)) });
    }
}
