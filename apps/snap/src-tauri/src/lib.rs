//! Soffitta Screenshot: a picture of an area of the screen (or all of it), marked with arrows,
//! boxes and blur (to hide names, numbers, faces), then copied or saved as PNG. The screen is
//! frozen first (see grab.rs); the marks are drawn in the window; nothing is sent anywhere.

mod capture;
mod grab;
mod settings;

use std::path::PathBuf;
use std::sync::Mutex;
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, Emitter};
use tauri_plugin_dialog::DialogExt;

/// The last picture taken (the area chosen).
#[derive(Default)]
struct Last(Mutex<Option<capture::Shot>>);

/// The overlay's answer: the area chosen, in pixels of the frozen screen.
#[tauri::command]
fn snap_crop(app: AppHandle, x: u32, y: u32, w: u32, h: u32, grab: tauri::State<'_, grab::Grab>, last: tauri::State<'_, Last>) -> Result<(), String> {
    let cut = {
        let frame = grab.frame.lock().map_err(|_| "busy")?;
        frame.as_ref().and_then(|f| f.crop(x, y, w, h))
    };
    grab::close_overlay(&app, &grab);
    let cut = cut.ok_or("empty")?;
    *last.0.lock().map_err(|_| "busy")? = Some(cut);
    let _ = app.emit_to("main", "shot", ());
    Ok(())
}

/// The last picture: width and height (4 bytes each, little endian), then RGBA.
#[tauri::command]
fn shot_frame(last: tauri::State<'_, Last>) -> Result<tauri::ipc::Response, String> {
    let slot = last.0.lock().map_err(|_| "busy")?;
    let s = slot.as_ref().ok_or("no picture")?;
    let mut out = Vec::with_capacity(8 + s.rgba.len());
    out.extend_from_slice(&s.width.to_le_bytes());
    out.extend_from_slice(&s.height.to_le_bytes());
    out.extend_from_slice(&s.rgba);
    Ok(tauri::ipc::Response::new(out))
}

fn png_body(request: &Request<'_>) -> Result<Vec<u8>, String> {
    match request.body() {
        InvokeBody::Raw(b) if b.starts_with(b"\x89PNG") && b.len() < 200 * 1024 * 1024 => Ok(b.clone()),
        _ => Err("not a PNG".into()),
    }
}

/// Saves the marked picture (PNG bytes from the window) where the person picks.
#[tauri::command]
async fn save_png(app: AppHandle, request: Request<'_>) -> Result<Option<String>, String> {
    let png = png_body(&request)?;
    let name = request
        .headers()
        .get("x-name")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.chars().filter(|c| c.is_alphanumeric() || "-_ ".contains(*c)).take(60).collect::<String>())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "screenshot".into());
    let Some(picked) = app.dialog().file().add_filter("PNG", &["png"]).set_file_name(format!("{name}.png")).blocking_save_file() else {
        return Ok(None);
    };
    let mut path: PathBuf = picked.into_path().map_err(|e| e.to_string())?;
    if path.extension().map(|e| !e.eq_ignore_ascii_case("png")).unwrap_or(true) {
        path.set_extension("png");
    }
    std::fs::write(&path, png).map_err(|e| e.to_string())?;
    Ok(Some(path.to_string_lossy().into_owned()))
}

/// The app's clipboard, kept alive (on Linux a copied picture lives as long as it does).
#[derive(Default)]
struct Clip(Mutex<Option<arboard::Clipboard>>);

/// Copies the marked picture (PNG bytes from the window) as a picture.
#[tauri::command]
fn copy_png(request: Request<'_>, clip: tauri::State<'_, Clip>) -> Result<(), String> {
    let png = png_body(&request)?;
    let img = image::load_from_memory_with_format(&png, image::ImageFormat::Png).map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = img.dimensions();
    let mut slot = clip.0.lock().map_err(|_| "busy")?;
    if slot.is_none() {
        *slot = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
    }
    slot.as_mut()
        .expect("just set")
        .set_image(arboard::ImageData { width: w as usize, height: h as usize, bytes: img.into_raw().into() })
        .map_err(|e| e.to_string())
}

/// Ctrl+Alt+S (Ctrl+Option+S on a Mac): a new screenshot from any program.
fn hotkey() -> tauri_plugin_global_shortcut::Shortcut {
    use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyS)
}

mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    // The window starts it, the same way as its own button (it may be hidden).
                    if event.state == ShortcutState::Pressed && *shortcut == hotkey() {
                        let _ = app.emit_to("main", "hotkey", ());
                    }
                })
                .build(),
        )
        .setup(|app| {
            window::setup(app.handle(), settings::settings_path());
            // Another program may own the key; the button in the window still works then.
            let _ = app.global_shortcut().register(hotkey());
            Ok(())
        })
        .manage(grab::Grab::default())
        .manage(Last::default())
        .manage(Clip::default())
        .invoke_handler(tauri::generate_handler![
            window::win_ready,
            window::win_zoom,
            window::win_theme,
            window::report_problem,
            grab::grab_start,
            grab::grab_frame,
            grab::grab_cancel,
            snap_crop,
            shot_frame,
            save_png,
            copy_png,
            settings::load_settings,
            settings::save_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Screenshot");
}

#[cfg(test)]
mod tests {
    use super::capture::Shot;

    #[test]
    fn crop_keeps_rows() {
        let s = Shot { width: 4, height: 3, rgba: (0..48).map(|i| i as u8).collect() };
        let c = s.crop(1, 1, 2, 2).unwrap();
        assert_eq!((c.width, c.height), (2, 2));
        // Row 1 starts at pixel 4 (byte 16); x = 1 → byte 20.
        assert_eq!(&c.rgba[..8], &[20, 21, 22, 23, 24, 25, 26, 27]);
        assert_eq!(&c.rgba[8..12], &[36, 37, 38, 39]);
        // Asking past the edge is cut to the picture.
        assert_eq!(s.crop(3, 2, 10, 10).map(|c| (c.width, c.height)), Some((1, 1)));
    }
}
