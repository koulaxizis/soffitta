//! The frozen screen: the main window steps aside, a picture of the screen under the pointer is
//! taken, and a borderless window ("overlay") shows it full size, so the person can point at a
//! colour or drag a rectangle on it. Esc or a right click cancels.

use crate::capture::{capture, Area, Shot};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

#[derive(Default)]
pub struct Grab {
    pub frame: Mutex<Option<Shot>>,
}

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// The screen under the pointer (or the main one).
fn screen_area(app: &AppHandle) -> Option<Area> {
    let monitors = app.available_monitors().ok()?;
    let cursor = app.cursor_position().ok();
    let hit = cursor.and_then(|c| {
        monitors.iter().find(|m| {
            let (p, s) = (m.position(), m.size());
            c.x >= p.x as f64 && c.y >= p.y as f64 && c.x < p.x as f64 + s.width as f64 && c.y < p.y as f64 + s.height as f64
        })
    });
    let m = hit.cloned().or_else(|| app.primary_monitor().ok().flatten()).or_else(|| monitors.first().cloned())?;
    let (p, s, k) = (m.position(), m.size(), m.scale_factor());
    Some(Area {
        x: p.x,
        y: p.y,
        w: s.width,
        h: s.height,
        lx: p.x as f64 / k,
        ly: p.y as f64 / k,
        lw: s.width as f64 / k,
        lh: s.height as f64 / k,
    })
}

/// Hides the window, waits `delay_ms`, takes the picture and opens the overlay.
#[tauri::command]
pub async fn grab_start(app: AppHandle, delay_ms: u64, mode: String, grab: tauri::State<'_, Grab>) -> Result<(), String> {
    let mode = if mode == "color" { "color" } else { "snap" };
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
    // Let the window disappear from the screen (and the menus close) before the picture.
    tokio_sleep(Duration::from_millis(250 + delay_ms.min(10_000))).await;
    let Some(area) = screen_area(&app) else {
        show_main(&app);
        return Err("no screen".into());
    };
    let shot = match tauri::async_runtime::spawn_blocking(move || capture(area)).await.map_err(|e| e.to_string())? {
        Ok(s) => s,
        Err(e) => {
            show_main(&app);
            return Err(e);
        }
    };
    *grab.frame.lock().map_err(|_| "busy")? = Some(shot);
    if let Some(old) = app.get_webview_window("overlay") {
        let _ = old.close();
    }
    let url = format!("overlay.html?mode={mode}");
    let mut b = WebviewWindowBuilder::new(&app, "overlay", WebviewUrl::App(url.into()))
        .title("Soffitta")
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .focused(true)
        .visible(true);
    if cfg!(all(unix, not(target_os = "macos"))) {
        b = b.fullscreen(true);
    } else {
        b = b.position(area.lx, area.ly).inner_size(area.lw, area.lh);
    }
    if let Err(e) = b.build() {
        show_main(&app);
        return Err(e.to_string());
    }
    Ok(())
}

async fn tokio_sleep(d: Duration) {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    std::thread::spawn(move || {
        std::thread::sleep(d);
        let _ = tx.send(());
    });
    let _ = tauri::async_runtime::spawn_blocking(move || rx.recv()).await;
}

/// The frozen screen for the overlay: width and height (4 bytes each, little endian), then RGBA.
#[tauri::command]
pub fn grab_frame(grab: tauri::State<'_, Grab>) -> Result<tauri::ipc::Response, String> {
    let slot = grab.frame.lock().map_err(|_| "busy")?;
    let s = slot.as_ref().ok_or("no picture")?;
    let mut out = Vec::with_capacity(8 + s.rgba.len());
    out.extend_from_slice(&s.width.to_le_bytes());
    out.extend_from_slice(&s.height.to_le_bytes());
    out.extend_from_slice(&s.rgba);
    Ok(tauri::ipc::Response::new(out))
}

/// Closes the overlay without a result.
#[tauri::command]
pub fn grab_cancel(app: AppHandle, grab: tauri::State<'_, Grab>) {
    close_overlay(&app, &grab);
    let _ = app.emit_to("main", "grab-cancelled", ());
}

pub fn close_overlay(app: &AppHandle, grab: &Grab) {
    if let Ok(mut f) = grab.frame.lock() {
        *f = None;
    }
    if let Some(w) = app.get_webview_window("overlay") {
        let _ = w.close();
    }
    show_main(app);
}
