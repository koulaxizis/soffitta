//! Soffitta Password generator: a strong password with one click. The password is made in the
//! window by `pass-core.js` (shared with orOS, crypto.getRandomValues). Rust only puts it on the
//! clipboard, marked as secret so clipboard history and cloud sync skip it where the system
//! supports that, and clears it again after 30 seconds if it is still there. Nothing is stored.

mod settings;

use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long a copied password stays on the clipboard.
const CLEAR_AFTER: Duration = Duration::from_secs(30);
const MAX_LEN: usize = 512;

/// One clipboard for the app's life (on Linux the copied text lives as long as it does).
#[derive(Clone, Default)]
struct Clip(Arc<Mutex<Option<arboard::Clipboard>>>);

impl Clip {
    fn with<T>(&self, f: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>) -> Result<T, String> {
        let mut slot = self.0.lock().map_err(|_| "busy".to_string())?;
        if slot.is_none() {
            *slot = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
        }
        f(slot.as_mut().expect("just set")).map_err(|e| e.to_string())
    }
}

fn set_secret(cb: &mut arboard::Clipboard, text: &str) -> Result<(), arboard::Error> {
    #[allow(unused_mut)]
    let mut set = cb.set();
    #[cfg(windows)]
    {
        use arboard::SetExtWindows;
        set = set.exclude_from_history().exclude_from_cloud();
    }
    #[cfg(target_os = "macos")]
    {
        use arboard::SetExtApple;
        set = set.exclude_from_history();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use arboard::SetExtLinux;
        set = set.exclude_from_history();
    }
    set.text(text)
}

fn fits(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_LEN && !text.contains(['\n', '\r', '\0'])
}

/// Copies the password, then clears the clipboard after 30 s if it still holds it.
#[tauri::command]
fn copy_secret(text: String, clip: tauri::State<'_, Clip>) -> Result<(), String> {
    if !fits(&text) {
        return Err("bad length".into());
    }
    clip.with(|cb| set_secret(cb, &text))?;
    let clip = clip.inner().clone();
    std::thread::spawn(move || {
        std::thread::sleep(CLEAR_AFTER);
        let _ = clip.with(|cb| {
            if cb.get_text().map(|now| now == text).unwrap_or(false) {
                cb.clear()?;
            }
            Ok(())
        });
    });
    Ok(())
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
        .invoke_handler(tauri::generate_handler![window::win_ready, window::win_zoom, window::win_theme, window::report_problem, copy_secret, settings::load_settings, settings::save_settings])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Password generator");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_line_passwords_of_sane_length() {
        assert!(fits("Abc!123x"));
        assert!(!fits(""));
        assert!(!fits(&"x".repeat(MAX_LEN + 1)));
        assert!(!fits("two\nlines"));
    }
}
