//! Soffitta QR code: a QR code from text, a link or a Wi‑Fi network, saved as PNG or SVG or
//! copied as a picture. Made on this computer; nothing is sent anywhere.

mod settings;

use qrcode::{Color, EcLevel, QrCode};
use std::path::PathBuf;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

/// White border around the code, in modules (the standard asks for 4).
const QUIET: usize = 4;
/// Pixels per module in the PNG and the copied picture.
const SCALE: usize = 16;

/// The code's modules, row by row (true = dark).
struct Matrix {
    width: usize,
    dark: Vec<bool>,
}

fn encode(text: &str) -> Result<Matrix, String> {
    if text.is_empty() {
        return Err("empty".into());
    }
    let code = QrCode::with_error_correction_level(text.as_bytes(), EcLevel::M).map_err(|_| "too long".to_string())?;
    let dark = code.to_colors().into_iter().map(|c| c == Color::Dark).collect();
    Ok(Matrix { width: code.width(), dark })
}

/// For the window's preview: the width and one '1' / '0' per module.
#[derive(serde::Serialize)]
struct Preview {
    width: usize,
    modules: String,
}

#[tauri::command]
fn preview(text: String) -> Result<Preview, String> {
    let m = encode(&text)?;
    Ok(Preview { width: m.width, modules: m.dark.iter().map(|&d| if d { '1' } else { '0' }).collect() })
}

/// Greyscale pixels, quiet zone included: (side, pixels).
fn pixels(m: &Matrix) -> (usize, Vec<u8>) {
    let side = (m.width + 2 * QUIET) * SCALE;
    let mut px = vec![255u8; side * side];
    for y in 0..m.width {
        for x in 0..m.width {
            if m.dark[y * m.width + x] {
                for dy in 0..SCALE {
                    let row = ((y + QUIET) * SCALE + dy) * side;
                    let start = row + (x + QUIET) * SCALE;
                    px[start..start + SCALE].fill(0);
                }
            }
        }
    }
    (side, px)
}

fn png_bytes(m: &Matrix) -> Result<Vec<u8>, String> {
    let (side, px) = pixels(m);
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, side as u32, side as u32);
        enc.set_color(png::ColorType::Grayscale);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(&px).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// One path of unit squares: small, sharp at any size, prints well.
fn svg(m: &Matrix) -> String {
    let side = m.width + 2 * QUIET;
    let mut d = String::new();
    for y in 0..m.width {
        for x in 0..m.width {
            if m.dark[y * m.width + x] {
                d.push_str(&format!("M{} {}h1v1h-1z", x + QUIET, y + QUIET));
            }
        }
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {side} {side}\" width=\"{px}\" height=\"{px}\" shape-rendering=\"crispEdges\"><rect width=\"{side}\" height=\"{side}\" fill=\"#fff\"/><path fill=\"#000\" d=\"{d}\"/></svg>\n",
        px = side * 10
    )
}

/// Asks where to save, then writes a PNG or an SVG. Returns the file's path, or nothing when
/// the person cancels.
#[tauri::command]
async fn save(app: AppHandle, text: String, kind: String, name: String) -> Result<Option<String>, String> {
    let m = encode(&text)?;
    let (ext, label) = if kind == "svg" { ("svg", "SVG") } else { ("png", "PNG") };
    let base: String = name.chars().filter(|c| !"\\/:*?\"<>|".contains(*c)).take(60).collect();
    let file = format!("{}.{ext}", if base.trim().is_empty() { "qr" } else { base.trim() });
    let Some(picked) = app.dialog().file().add_filter(label, &[ext]).set_file_name(&file).blocking_save_file() else {
        return Ok(None);
    };
    let mut path: PathBuf = picked.into_path().map_err(|e| e.to_string())?;
    if path.extension().is_none() {
        path.set_extension(ext);
    }
    if ext == "svg" {
        std::fs::write(&path, svg(&m)).map_err(|e| e.to_string())?;
    } else {
        std::fs::write(&path, png_bytes(&m)?).map_err(|e| e.to_string())?;
    }
    Ok(Some(path.to_string_lossy().into_owned()))
}

/// Copies the code as a picture, to paste into a document or a chat.
#[tauri::command]
fn copy_image(text: String) -> Result<(), String> {
    let m = encode(&text)?;
    let (side, px) = pixels(&m);
    let rgba: Vec<u8> = px.iter().flat_map(|&g| [g, g, g, 255]).collect();
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_image(arboard::ImageData { width: side, height: side, bytes: rgba.into() }).map_err(|e| e.to_string())?;
    // On Linux the picture lives as long as the clipboard object; keep it for the app's life.
    std::mem::forget(cb);
    Ok(())
}

/// The text of the first QR code found in a picture (a photo or a screenshot).
fn read_picture(path: &std::path::Path) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if meta.len() > 60 * 1024 * 1024 {
        return Err("too large".into());
    }
    let img = image::ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|_| "not a picture".to_string())?;
    // Big photos are read faster and just as well at about 2000 px.
    let img = if img.width().max(img.height()) > 2000 { img.resize(2000, 2000, image::imageops::FilterType::Triangle) } else { img };
    let grey = img.to_luma8();
    let mut prepared = rqrr::PreparedImage::prepare(grey);
    for grid in prepared.detect_grids() {
        if let Ok((_, text)) = grid.decode() {
            return Ok(text);
        }
    }
    Err("no code".into())
}

/// Asks for a picture and reads the QR code in it. Nothing when the person cancels.
#[tauri::command]
async fn read_qr(app: AppHandle) -> Result<Option<String>, String> {
    let Some(picked) = app
        .dialog()
        .file()
        .add_filter("Pictures", &["png", "jpg", "jpeg", "webp", "bmp", "gif"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = picked.into_path().map_err(|e| e.to_string())?;
    read_picture(&path).map(Some)
}

/// Reads the QR code in a picture dropped on the window.
#[tauri::command]
async fn read_dropped(paths: Vec<String>) -> Result<String, String> {
    let first = paths.first().ok_or("no file")?;
    read_picture(std::path::Path::new(first))
}

/// Prints the page: only the Wi‑Fi card is on paper (the page's print styles).
#[tauri::command]
fn print_card(window: tauri::WebviewWindow) -> Result<(), String> {
    window.print().map_err(|e| e.to_string())
}

mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            window::setup(app.handle(), settings::settings_path());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window::win_ready,
            window::win_zoom,
            window::win_theme,
            window::report_problem,
            read_dropped,
            preview,
            save,
            copy_image,
            read_qr,
            print_card,
            settings::load_settings, settings::save_settings])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta QR code");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_refuses() {
        let m = encode("https://soffitta.site/").unwrap();
        assert_eq!(m.dark.len(), m.width * m.width);
        assert!(m.width >= 21);
        // Finder pattern: the top-left corner is dark.
        assert!(m.dark[0]);
        assert!(encode("").is_err());
        assert!(encode(&"x".repeat(5000)).is_err());
    }

    #[test]
    fn reads_a_code_back_from_a_picture() {
        let text = "WIFI:T:WPA;S:Σπίτι;P:kalimera-2026;;";
        let m = encode(text).unwrap();
        let (side, px) = pixels(&m);
        let dir = std::env::temp_dir().join(format!("soffitta-qr-read-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("code.png");
        image::GrayImage::from_raw(side as u32, side as u32, px).unwrap().save(&p).unwrap();
        assert_eq!(read_picture(&p).unwrap(), text);
        let blank = dir.join("blank.png");
        image::GrayImage::from_pixel(200, 200, image::Luma([255])).save(&blank).unwrap();
        assert!(read_picture(&blank).is_err());
        std::fs::write(dir.join("x.png"), b"nope").unwrap();
        assert!(read_picture(&dir.join("x.png")).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn png_and_svg() {
        let m = encode("WIFI:T:WPA;S:Home;P:secret;;").unwrap();
        let png = png_bytes(&m).unwrap();
        assert_eq!(&png[1..4], b"PNG");
        let (side, px) = pixels(&m);
        assert_eq!(px.len(), side * side);
        assert_eq!(px[0], 255); // quiet zone is white
        let s = svg(&m);
        assert!(s.starts_with("<svg") && s.contains("h1v1h-1z"));
    }
}
