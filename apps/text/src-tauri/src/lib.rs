//! Soffitta Clean text: paste text, tidy it (spaces, broken lines, capitals, accents) and copy
//! it back as plain text. The tidying is `text-core.js` (shared with orOS); Rust only reads and
//! writes the clipboard as plain text, which also drops any formatting.

mod settings;

use std::sync::Mutex;

/// Text bigger than this (about 5 MB) is not pasted.
const MAX_TEXT: usize = 5 * 1024 * 1024;

#[derive(Default)]
struct Clip(Mutex<Option<arboard::Clipboard>>);

impl Clip {
    fn with<T>(&self, f: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>) -> Result<T, String> {
        let mut slot = self.0.lock().map_err(|_| "busy".to_string())?;
        if slot.is_none() {
            *slot = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
        }
        f(slot.as_mut().expect("just set")).map_err(|e| e.to_string())
    }
}

fn fits(text: &str) -> bool {
    text.len() <= MAX_TEXT
}

/// The clipboard's text, without formatting.
#[tauri::command]
fn paste(clip: tauri::State<'_, Clip>) -> Result<String, String> {
    let text = clip.with(|cb| cb.get_text())?;
    if !fits(&text) {
        return Err("too big".into());
    }
    Ok(text)
}

/// Puts plain text on the clipboard.
#[tauri::command]
fn copy(text: String, clip: tauri::State<'_, Clip>) -> Result<(), String> {
    if !fits(&text) {
        return Err("too big".into());
    }
    clip.with(|cb| cb.set_text(text))
}

/// The text of a plain-text file dropped on the window (.txt, .md, .csv and the like).
#[tauri::command]
async fn open_text(paths: Vec<String>) -> Result<String, String> {
    let first = paths.first().ok_or("no file")?;
    let path = std::path::Path::new(first);
    let meta = std::fs::metadata(path).map_err(|_| "unreadable".to_string())?;
    if !meta.is_file() {
        return Err("not text".into());
    }
    if meta.len() as usize > MAX_TEXT {
        return Err("too big".into());
    }
    let bytes = std::fs::read(path).map_err(|_| "unreadable".to_string())?;
    plain(bytes)
}

/// Only text: UTF-8 (with or without a BOM) or UTF-16 with a BOM; anything else is refused.
fn plain(bytes: Vec<u8>) -> Result<String, String> {
    let text = if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8(rest.to_vec()).map_err(|_| "not text".to_string())?
    } else if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        let le = bytes[0] == 0xFF;
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) })
            .collect();
        String::from_utf16(&units).map_err(|_| "not text".to_string())?
    } else {
        String::from_utf8(bytes).map_err(|_| "not text".to_string())?
    };
    if text.contains('\0') {
        return Err("not text".into());
    }
    Ok(text)
}

mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Clip::default())
        .setup(|app| {
            window::setup(app.handle(), settings::settings_path());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![window::win_ready, window::win_zoom, window::win_theme, window::report_problem, open_text, paste, copy, settings::load_settings, settings::save_settings])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Clean text");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_text_files_open() {
        assert_eq!(plain("Καλημέρα\n".as_bytes().to_vec()).unwrap(), "Καλημέρα\n");
        assert_eq!(plain(vec![0xEF, 0xBB, 0xBF, b'a']).unwrap(), "a");
        assert_eq!(plain(vec![0xFF, 0xFE, b'h', 0, b'i', 0]).unwrap(), "hi");
        assert!(plain(vec![0x89, b'P', b'N', b'G', 0, 0xFF]).is_err());
        assert!(plain(vec![b'a', 0, b'b']).is_err());
    }

    #[test]
    fn size_limit() {
        assert!(fits("γεια"));
        assert!(!fits(&"x".repeat(MAX_TEXT + 1)));
    }
}
