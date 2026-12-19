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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Clip::default())
        .invoke_handler(tauri::generate_handler![paste, copy, settings::load_settings, settings::save_settings])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Clean text");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_limit() {
        assert!(fits("γεια"));
        assert!(!fits(&"x".repeat(MAX_TEXT + 1)));
    }
}
