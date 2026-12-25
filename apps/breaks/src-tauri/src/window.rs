//! Soffitta window: the same file in every tool (keep the copies identical).
//!
//! - The main window starts hidden and shows once the page has drawn itself (`win_ready`),
//!   on the system's light or dark background, so it opens without a white flash.
//!   If the page never says so, it shows after 3 seconds anyway.
//! - It comes back at the size and place it was left (only where that place is still on a
//!   screen) and with the text size chosen with Ctrl + / Ctrl − (`win_zoom`).
//! - The theme button (`win_theme`): "auto" follows the system, "light" and "dark" set the
//!   window's theme, so the page's own `prefers-color-scheme` colours follow it at once.
//! - `report_problem` opens a new GitHub issue for Soffitta in the browser, only when the
//!   person clicks "Report a problem", with what the window filled in (no personal details).
//!
//! All of it is kept under "window" in the tool's own settings file next to the app;
//! `carry` keeps it there when the page saves its own settings.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{Manager, PhysicalPosition, PhysicalSize, Theme, WebviewWindow, WindowEvent};

const ZOOM_MIN: f64 = 0.8;
const ZOOM_MAX: f64 = 1.5;
const ISSUES: &str = "https://github.com/koulaxizis/soffitta/issues/new?";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub max: bool,
}

struct Inner {
    path: Option<PathBuf>,
    geo: Option<Geometry>,
    zoom: f64,
    /// When the geometry last changed and is not written yet.
    dirty: Option<Instant>,
    shown: bool,
    /// "auto", "light" or "dark".
    theme: &'static str,
    /// When a system change was last undone, so that it is never undone in a loop.
    undone: Option<Instant>,
}

#[derive(Clone)]
pub struct Win(Arc<Mutex<Inner>>);

fn read(path: &Option<PathBuf>) -> Value {
    path.as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}

/// The saved window part of a settings file, checked.
pub fn parse(v: &Value) -> (Option<Geometry>, f64) {
    let w = &v["window"];
    let num = |k: &str| w[k].as_f64().filter(|n| n.is_finite());
    let zoom = num("zoom").map(|z| z.clamp(ZOOM_MIN, ZOOM_MAX)).unwrap_or(1.0);
    let geo = match (num("x"), num("y"), num("w"), num("h")) {
        (Some(x), Some(y), Some(ww), Some(hh)) if ww >= 200.0 && hh >= 200.0 && ww < 20000.0 && hh < 20000.0 && x.abs() < 1e6 && y.abs() < 1e6 => {
            Some(Geometry { x: x as i32, y: y as i32, w: ww as u32, h: hh as u32, max: w["max"].as_bool() == Some(true) })
        }
        _ => None,
    };
    (geo, zoom)
}

/// The saved theme: "light" or "dark" when chosen, otherwise "auto" (the system's).
pub fn parse_theme(v: &Value) -> &'static str {
    theme_name(v["window"]["theme"].as_str().unwrap_or(""))
}

/// Anything but "light" or "dark" is "auto".
pub fn theme_name(t: &str) -> &'static str {
    match t {
        "light" => "light",
        "dark" => "dark",
        _ => "auto",
    }
}

fn wanted(theme: &str) -> Option<Theme> {
    match theme {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    }
}

/// Sets the window's theme ("auto": the system's again) and the background under the page.
fn apply_theme(w: &WebviewWindow, theme: &str) {
    let _ = w.set_theme(wanted(theme));
    let dark = match wanted(theme) {
        Some(t) => t == Theme::Dark,
        None => matches!(w.theme(), Ok(Theme::Dark)),
    };
    let bg = if dark { tauri::window::Color(26, 33, 48, 255) } else { tauri::window::Color(255, 255, 255, 255) };
    let _ = w.set_background_color(Some(bg));
}

fn window_value(geo: Option<Geometry>, zoom: f64, theme: &str) -> Value {
    let mut o = json!({ "zoom": (zoom * 100.0).round() / 100.0, "theme": theme });
    if let Some(g) = geo {
        o["x"] = json!(g.x);
        o["y"] = json!(g.y);
        o["w"] = json!(g.w);
        o["h"] = json!(g.h);
        o["max"] = json!(g.max);
    }
    o
}

/// The page saves its own settings and knows nothing of "window": keep the one in the file.
pub fn carry(path: &Path, json: &str) -> String {
    let Ok(mut new) = serde_json::from_str::<Value>(json) else { return json.to_string() };
    let Some(obj) = new.as_object_mut() else { return json.to_string() };
    obj.remove("window");
    if let Some(w) = read(&Some(path.to_path_buf())).get("window") {
        obj.insert("window".into(), w.clone());
    }
    new.to_string()
}

impl Win {
    fn write(&self) {
        let (path, value) = {
            let Ok(mut s) = self.0.lock() else { return };
            s.dirty = None;
            (s.path.clone(), window_value(s.geo, s.zoom, s.theme))
        };
        let Some(p) = path else { return };
        let mut all = read(&Some(p.clone()));
        if all.get("window") == Some(&value) {
            return;
        }
        all["window"] = value;
        let _ = std::fs::write(p, all.to_string());
    }

    fn note(&self, w: &WebviewWindow) {
        // Keep the last normal size and place; a minimised window tells nothing.
        if w.is_minimized().unwrap_or(false) {
            return;
        }
        let max = w.is_maximized().unwrap_or(false);
        let Ok(mut s) = self.0.lock() else { return };
        if !s.shown {
            return;
        }
        if max {
            if let Some(g) = s.geo.as_mut() {
                g.max = true;
            }
        } else if let (Ok(p), Ok(z)) = (w.outer_position(), w.inner_size()) {
            s.geo = Some(Geometry { x: p.x, y: p.y, w: z.width, h: z.height, max: false });
        }
        s.dirty = Some(Instant::now());
    }
}

/// True when the window's top-left corner area sits on one of the screens.
pub fn on_screen(g: &Geometry, screens: &[(i32, i32, u32, u32)]) -> bool {
    screens.iter().any(|&(sx, sy, sw, sh)| {
        let (right, bottom) = (sx + sw as i32, sy + sh as i32);
        g.x + 60 >= sx && g.x + 60 < right && g.y + 20 >= sy && g.y + 20 < bottom
    })
}

/// Call once in `setup`, with the tool's settings file. Restores the main window and shows it
/// when the page is ready (or after 3 s).
pub fn setup(app: &tauri::AppHandle, settings: Option<PathBuf>) {
    let all = read(&settings);
    let (geo, zoom) = parse(&all);
    let theme = parse_theme(&all);
    let win = Win(Arc::new(Mutex::new(Inner { path: settings, geo, zoom, dirty: None, shown: false, theme, undone: None })));
    app.manage(win.clone());
    let Some(w) = app.get_webview_window("main") else { return };

    // The chosen theme (or the system's) and the page's own background under it from the start.
    if theme == "auto" {
        let dark = matches!(w.theme(), Ok(Theme::Dark));
        let bg = if dark { tauri::window::Color(26, 33, 48, 255) } else { tauri::window::Color(255, 255, 255, 255) };
        let _ = w.set_background_color(Some(bg));
    } else {
        apply_theme(&w, theme);
    }

    if let Some(g) = geo {
        let screens: Vec<(i32, i32, u32, u32)> = w
            .available_monitors()
            .unwrap_or_default()
            .iter()
            .map(|m| {
                let a = m.work_area();
                (a.position.x, a.position.y, a.size.width, a.size.height)
            })
            .collect();
        let _ = w.set_size(PhysicalSize::new(g.w, g.h));
        if on_screen(&g, &screens) {
            let _ = w.set_position(PhysicalPosition::new(g.x, g.y));
        } else {
            let _ = w.center();
        }
        if g.max {
            let _ = w.maximize();
        }
    }

    {
        let win = win.clone();
        let ww = w.clone();
        w.on_window_event(move |e| match e {
            WindowEvent::Moved(_) | WindowEvent::Resized(_) => win.note(&ww),
            // A system change can reach the window even with a theme chosen (Linux): keep the
            // chosen one, at most once a second.
            WindowEvent::ThemeChanged(now) => {
                let redo = match win.0.lock() {
                    Ok(mut s) => match wanted(s.theme) {
                        Some(t) if t != *now && s.undone.map(|u| u.elapsed() > Duration::from_secs(1)).unwrap_or(true) => {
                            s.undone = Some(Instant::now());
                            Some(s.theme)
                        }
                        _ => None,
                    },
                    Err(_) => None,
                };
                if let Some(t) = redo {
                    apply_theme(&ww, t);
                }
            }
            WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed => win.write(),
            WindowEvent::Focused(false) => {
                if win.0.lock().map(|s| s.dirty.is_some()).unwrap_or(false) {
                    win.write();
                }
            }
            _ => {}
        });
    }

    // Written a moment after the last move; and shown anyway if the page stays silent.
    let started = Instant::now();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(700));
        let (dirty, shown) = match win.0.lock() {
            Ok(s) => (s.dirty, s.shown),
            Err(_) => return,
        };
        if !shown && started.elapsed() > Duration::from_secs(3) {
            show(&win, &w);
        }
        if dirty.map(|d| d.elapsed() > Duration::from_millis(1500)).unwrap_or(false) {
            win.write();
        }
    });
}

fn show(win: &Win, w: &WebviewWindow) {
    let first = match win.0.lock() {
        Ok(mut s) => !std::mem::replace(&mut s.shown, true),
        Err(_) => false,
    };
    if first {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Asked first with `show: false` for the text size to use, then with `show: true` once the
/// page has drawn itself at that size: only then does the window appear.
#[tauri::command]
pub fn win_ready(window: WebviewWindow, win: tauri::State<'_, Win>, show: Option<bool>) -> f64 {
    if show != Some(false) && window.label() == "main" {
        self::show(&win, &window);
    }
    win.0.lock().map(|s| s.zoom).unwrap_or(1.0)
}

/// The text size chosen with Ctrl + / Ctrl − / Ctrl 0 (0.8–1.5), kept for next time.
#[tauri::command]
pub fn win_zoom(zoom: f64, win: tauri::State<'_, Win>) -> f64 {
    let z = if zoom.is_finite() { zoom.clamp(ZOOM_MIN, ZOOM_MAX) } else { 1.0 };
    if let Ok(mut s) = win.0.lock() {
        s.zoom = z;
    }
    win.write();
    z
}

/// The theme chosen with the button (None: the system's), for a tool's other windows.
pub fn chosen_theme(app: &tauri::AppHandle) -> Option<Theme> {
    app.try_state::<Win>().and_then(|w| w.0.lock().ok().and_then(|s| wanted(s.theme)))
}

/// The theme button: with `theme` ("auto", "light" or "dark") sets and keeps it; without,
/// only tells the one in use.
#[tauri::command]
pub fn win_theme(window: WebviewWindow, win: tauri::State<'_, Win>, theme: Option<String>) -> String {
    let Some(t) = theme else {
        return win.0.lock().map(|s| s.theme).unwrap_or("auto").to_string();
    };
    let t = theme_name(&t);
    if let Ok(mut s) = win.0.lock() {
        s.theme = t;
    }
    apply_theme(&window, t);
    win.write();
    t.to_string()
}

/// Paths can hold a person's name: they never go into a report.
pub fn without_paths(text: &str) -> String {
    text.split_whitespace()
        .map(|w| {
            let t = w.trim_matches(|c: char| "\"'«»()[],;".contains(c));
            let drive = t.len() > 2 && t.as_bytes()[1] == b':' && (t.as_bytes()[2] == b'\\' || t.as_bytes()[2] == b'/');
            if drive || t.starts_with('~') || t.contains('/') || t.contains('\\') {
                "[…]"
            } else {
                w
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The address of a new Soffitta issue: the tool, its version, the system and the message
/// the window showed (without paths). Nothing else.
pub fn issue_url(tool: &str, version: &str, message: &str) -> String {
    let message: String = without_paths(message).chars().take(600).collect();
    let title = format!("{tool} {version}: ");
    let body = format!(
        "**What happened?**\n\n(Write here what you were doing.)\n\n**Message**\n\n> {}\n\n---\nTool: {tool} {version}\nSystem: {} {}\n",
        if message.is_empty() { "-" } else { &message },
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    format!("{ISSUES}title={}&body={}", enc(&title), enc(&body))
}

/// "Report a problem": opens a new Soffitta issue in the browser, filled in as above.
/// Nothing is sent: the person reads it on GitHub and decides.
#[tauri::command]
pub fn report_problem(app: tauri::AppHandle, message: String) -> Result<(), String> {
    let info = app.package_info();
    let url = issue_url(&info.name, &info.version.to_string(), &message);
    #[cfg(windows)]
    let r = {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).creation_flags(0x0800_0000).spawn()
    };
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(&url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(&url).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod window_tests {
    use super::*;

    #[test]
    fn reads_only_sensible_windows() {
        let v = json!({ "lang": "el", "window": { "x": 100, "y": 50, "w": 500, "h": 700, "max": false, "zoom": 1.25 } });
        assert_eq!(parse(&v), (Some(Geometry { x: 100, y: 50, w: 500, h: 700, max: false }), 1.25));
        assert_eq!(parse(&json!({ "window": { "x": 1, "y": 1, "w": 50, "h": 700, "zoom": 9 } })), (None, 1.5));
        assert_eq!(parse(&json!({})), (None, 1.0));
    }

    #[test]
    fn reads_only_known_themes() {
        assert_eq!(parse_theme(&json!({ "window": { "theme": "dark" } })), "dark");
        assert_eq!(parse_theme(&json!({ "window": { "theme": "light" } })), "light");
        assert_eq!(parse_theme(&json!({ "window": { "theme": "Dark" } })), "auto");
        assert_eq!(parse_theme(&json!({ "window": { "theme": 3 } })), "auto");
        assert_eq!(parse_theme(&json!({})), "auto");
        assert_eq!(window_value(None, 1.0, "dark")["theme"], "dark");
        assert_eq!(wanted("auto"), None);
        assert_eq!(wanted("dark"), Some(Theme::Dark));
    }

    #[test]
    fn only_places_on_a_screen() {
        let screens = [(0, 0, 1920, 1040), (1920, 0, 2560, 1400)];
        let g = |x, y| Geometry { x, y, w: 400, h: 600, max: false };
        assert!(on_screen(&g(100, 100), &screens));
        assert!(on_screen(&g(3000, 200), &screens));
        assert!(!on_screen(&g(5000, 200), &screens));
        assert!(!on_screen(&g(100, -400), &screens));
    }

    #[test]
    fn the_page_keeps_the_window_part() {
        let p = std::env::temp_dir().join(format!("soffitta-window-carry-{}.json", std::process::id()));
        std::fs::write(&p, r#"{"lang":"en","window":{"x":1,"y":2,"w":300,"h":400,"zoom":1.1}}"#).unwrap();
        let out: Value = serde_json::from_str(&carry(&p, r#"{"lang":"el"}"#)).unwrap();
        assert_eq!(out["lang"], "el");
        assert_eq!(out["window"]["w"], 300);
        std::fs::remove_file(&p).unwrap();
        assert_eq!(carry(&p, r#"{"lang":"el"}"#), r#"{"lang":"el"}"#);
    }

    #[test]
    fn reports_carry_no_paths() {
        assert_eq!(without_paths("Could not read /home/maria/a.txt now"), "Could not read […] now");
        assert_eq!(without_paths("«C:\\Users\\Maria\\x.pdf» failed"), "[…] failed");
        let u = issue_url("Soffitta Check", "1.3.0", "a&b=c /home/x");
        assert!(u.starts_with("https://github.com/koulaxizis/soffitta/issues/new?title=Soffitta%20Check%201.3.0%3A%20&body="));
        assert!(u.contains("a%26b%3Dc%20%5B%E2%80%A6%5D"));
        assert!(!u.contains("home"));
    }
}
