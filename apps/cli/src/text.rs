//! English or Greek. `--lang` wins; otherwise the system's language decides.

use std::sync::OnceLock;

static GREEK: OnceLock<bool> = OnceLock::new();

pub fn init(lang: Option<&str>) {
    let el = match lang {
        Some(l) => l == "el",
        None => system_is_greek(),
    };
    let _ = GREEK.set(el);
}

pub fn greek() -> bool {
    *GREEK.get().unwrap_or(&false)
}

/// The text in the chosen language.
pub fn tr<'a>(en: &'a str, el: &'a str) -> &'a str {
    if greek() {
        el
    } else {
        en
    }
}

#[cfg_attr(windows, allow(dead_code))]
fn locale_is_greek(v: &str) -> bool {
    let v = v.to_ascii_lowercase();
    v == "el" || v.starts_with("el_") || v.starts_with("el-") || v.starts_with("el.")
}

#[cfg(unix)]
fn system_is_greek() -> bool {
    // The first one set wins, as in the C library.
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(key) {
            if !v.is_empty() {
                return locale_is_greek(&v);
            }
        }
    }
    false
}

#[cfg(windows)]
fn system_is_greek() -> bool {
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    // Primary language id 0x08 = Greek.
    (unsafe { GetUserDefaultUILanguage() } & 0x3ff) == 0x08
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greek_locales() {
        assert!(locale_is_greek("el_GR.UTF-8"));
        assert!(locale_is_greek("el"));
        assert!(locale_is_greek("EL-gr"));
        assert!(!locale_is_greek("en_US.UTF-8"));
        assert!(!locale_is_greek("C"));
        assert!(!locale_is_greek("ell"));
    }
}
