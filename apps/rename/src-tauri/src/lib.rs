//! Soffitta Batch rename: renames the files of one folder, with a preview first and Undo.
//! The window works out the new names; this side checks every pair again and renames in two
//! steps (through temporary names), so swaps like a↔b work and nothing is ever overwritten.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

const MAX_FILES: usize = 10_000;

#[derive(Serialize, Debug)]
struct Entry {
    name: String,
    /// Modified time, ms since 1970 (UTC); the window turns it into local time.
    mtime: f64,
    /// EXIF DateTimeOriginal (or DateTime) as "YYYY:MM:DD HH:MM:SS", for pictures.
    exif: Option<String>,
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.') || name.eq_ignore_ascii_case("desktop.ini") || name.eq_ignore_ascii_case("thumbs.db")
}

/// The plain files of a folder (no subfolders, no hidden files, no symlinks), by name.
#[tauri::command]
fn list(dir: PathBuf) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    for e in fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten() {
        let Ok(m) = fs::symlink_metadata(e.path()) else { continue };
        if !m.is_file() {
            continue;
        }
        let Ok(name) = e.file_name().into_string() else { continue };
        if is_hidden(&name) {
            continue;
        }
        let mtime = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis() as f64).unwrap_or(0.0);
        let exif = if is_picture(&name) { exif_date(&e.path()) } else { None };
        out.push(Entry { name, mtime, exif });
        if out.len() >= MAX_FILES {
            break;
        }
    }
    out.sort_by(|a, b| natural(&a.name, &b.name));
    Ok(out)
}

/// "img2" before "img10".
fn natural(a: &str, b: &str) -> std::cmp::Ordering {
    let key = |s: &str| {
        let mut parts: Vec<(String, u64)> = Vec::new();
        let mut text = String::new();
        let mut num = String::new();
        for c in s.to_lowercase().chars() {
            if c.is_ascii_digit() {
                num.push(c);
            } else {
                if !num.is_empty() {
                    parts.push((std::mem::take(&mut text), num.parse().unwrap_or(u64::MAX)));
                    num.clear();
                }
                text.push(c);
            }
        }
        parts.push((text, num.parse().unwrap_or(0)));
        parts
    };
    key(a).cmp(&key(b)).then(a.cmp(b))
}

fn is_picture(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    [".jpg", ".jpeg", ".tif", ".tiff", ".heic", ".dng", ".nef", ".cr2", ".arw"].iter().any(|e| l.ends_with(e))
}

fn exif_date(path: &Path) -> Option<String> {
    let mut buf = Vec::with_capacity(128 * 1024);
    File::open(path).ok()?.take(128 * 1024).read_to_end(&mut buf).ok()?;
    exif_from_bytes(&buf)
}

/// DateTimeOriginal (0x9003) from the Exif IFD, else DateTime (0x0132) from IFD0.
fn exif_from_bytes(buf: &[u8]) -> Option<String> {
    // TIFF data starts after "Exif\0\0" (JPEG APP1), or at 0 for TIFF-based raw files.
    let start = if buf.starts_with(b"II*\0") || buf.starts_with(b"MM\0*") {
        0
    } else {
        buf.windows(6).position(|w| w == b"Exif\0\0")? + 6
    };
    let t = buf.get(start..)?;
    let le = match t.get(0..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let u16_at = |o: usize| -> Option<u16> {
        let b = t.get(o..o + 2)?;
        Some(if le { u16::from_le_bytes([b[0], b[1]]) } else { u16::from_be_bytes([b[0], b[1]]) })
    };
    let u32_at = |o: usize| -> Option<u32> {
        let b = t.get(o..o + 4)?;
        Some(if le { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) } else { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) })
    };
    // Returns (tag → value offset or inline value) lookups for one IFD.
    let find = |ifd: usize, tag: u16| -> Option<u32> {
        let n = u16_at(ifd)? as usize;
        for i in 0..n.min(512) {
            let e = ifd + 2 + i * 12;
            if u16_at(e)? == tag {
                return u32_at(e + 8);
            }
        }
        None
    };
    let text_at = |off: u32| -> Option<String> {
        let b = t.get(off as usize..off as usize + 19)?;
        let s = std::str::from_utf8(b).ok()?;
        let ok = s.chars().enumerate().all(|(i, c)| match i {
            4 | 7 => c == ':',
            10 => c == ' ',
            13 | 16 => c == ':',
            _ => c.is_ascii_digit(),
        });
        (ok && !s.starts_with("0000")).then(|| s.to_string())
    };
    let ifd0 = u32_at(4)? as usize;
    if let Some(exif_ifd) = find(ifd0, 0x8769) {
        if let Some(s) = find(exif_ifd as usize, 0x9003).and_then(text_at) {
            return Some(s);
        }
    }
    find(ifd0, 0x0132).and_then(text_at)
}

fn valid_name(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 255
        && n != "."
        && n != ".."
        && !n.ends_with(' ')
        && !n.ends_with('.')
        && !n.chars().any(|c| c.is_control() || "\\/:*?\"<>|".contains(c))
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
struct Pair {
    from: String,
    to: String,
}

/// Checks the whole plan before touching anything.
fn check(dir: &Path, pairs: &[Pair]) -> Result<(), String> {
    if pairs.len() > MAX_FILES {
        return Err("too many".into());
    }
    let froms: HashSet<String> = pairs.iter().map(|p| p.from.to_lowercase()).collect();
    let mut tos = HashSet::new();
    for p in pairs {
        if !valid_name(&p.from) || !valid_name(&p.to) {
            return Err(format!("invalid name: {}", p.to));
        }
        let src = dir.join(&p.from);
        let m = fs::symlink_metadata(&src).map_err(|_| format!("missing: {}", p.from))?;
        if !m.is_file() {
            return Err(format!("not a file: {}", p.from));
        }
        // Case-insensitive, so it is also safe on Windows and macOS disks.
        if !tos.insert(p.to.to_lowercase()) {
            return Err(format!("same new name twice: {}", p.to));
        }
        if !froms.contains(&p.to.to_lowercase()) && dir.join(&p.to).exists() {
            return Err(format!("already exists: {}", p.to));
        }
    }
    Ok(())
}

#[derive(Serialize, Debug)]
struct Done {
    renamed: usize,
    /// The pairs to apply for Undo.
    undo: Vec<Pair>,
}

fn apply(dir: &Path, pairs: &[Pair]) -> Result<Done, String> {
    let pairs: Vec<&Pair> = pairs.iter().filter(|p| p.from != p.to).collect();
    let owned: Vec<Pair> = pairs.iter().map(|p| (*p).clone()).collect();
    check(dir, &owned)?;
    let tag = std::process::id();
    // Step 1: every file to a temporary name.
    let mut moved: Vec<(&Pair, PathBuf)> = Vec::new();
    for (i, p) in pairs.iter().enumerate() {
        let tmp = dir.join(format!(".soffitta-rename-{tag}-{i}.tmp"));
        if let Err(e) = fs::rename(dir.join(&p.from), &tmp) {
            // Put back what was moved and stop.
            for (q, t) in moved.iter().rev() {
                let _ = fs::rename(t, dir.join(&q.from));
            }
            return Err(format!("{}: {e}", p.from));
        }
        moved.push((p, tmp));
    }
    // Step 2: temporary names to the new names.
    let mut undo = Vec::new();
    for (p, tmp) in &moved {
        match fs::rename(tmp, dir.join(&p.to)) {
            Ok(()) => undo.push(Pair { from: p.to.clone(), to: p.from.clone() }),
            Err(_) => {
                let _ = fs::rename(tmp, dir.join(&p.from));
            }
        }
    }
    Ok(Done { renamed: undo.len(), undo })
}

#[tauri::command]
fn rename(dir: PathBuf, pairs: Vec<Pair>) -> Result<Done, String> {
    apply(&dir, &pairs)
}

#[tauri::command]
async fn pick_folder(app: AppHandle) -> Option<String> {
    let picked = app.dialog().file().blocking_pick_folder()?;
    picked.as_path().map(|p| p.to_string_lossy().into_owned())
}

/// Portable: settings live in a small JSON file next to the app.
const SETTINGS_FILE: &str = "soffitta-rename.json";
// Large enough for the last rename's Undo list (kept so Undo works after a restart).
const SETTINGS_MAX: usize = 4 * 1024 * 1024;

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
    let text = fs::read_to_string(portable_dir()?.join(SETTINGS_FILE)).ok()?;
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
    fs::write(&path, crate::window::carry(&path, &json)).map_err(|e| e.to_string())
}

/// The folder dropped on the window; for a dropped file, the folder it is in.
#[tauri::command]
fn dropped_folder(paths: Vec<String>) -> Option<String> {
    let p = std::path::PathBuf::from(paths.first()?);
    let dir = if p.is_dir() { p } else { p.parent()?.to_path_buf() };
    dir.is_dir().then(|| dir.to_string_lossy().into_owned())
}

mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            window::setup(app.handle(), settings_path());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![window::win_ready, window::win_zoom, window::win_theme, window::report_problem, dropped_folder, list, rename, pick_folder, load_settings, save_settings])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Batch rename");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("soffitta-rename-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn pair(a: &str, b: &str) -> Pair {
        Pair { from: a.into(), to: b.into() }
    }

    #[test]
    fn swap_and_undo_work() {
        let d = tmp("swap");
        fs::write(d.join("a.txt"), b"A").unwrap();
        fs::write(d.join("b.txt"), b"B").unwrap();
        let done = apply(&d, &[pair("a.txt", "b.txt"), pair("b.txt", "a.txt")]).unwrap();
        assert_eq!(done.renamed, 2);
        assert_eq!(fs::read(d.join("a.txt")).unwrap(), b"B");
        apply(&d, &done.undo).unwrap();
        assert_eq!(fs::read(d.join("a.txt")).unwrap(), b"A");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn never_overwrites_or_escapes_the_folder() {
        let d = tmp("safe");
        fs::write(d.join("a.txt"), b"A").unwrap();
        fs::write(d.join("keep.txt"), b"K").unwrap();
        assert!(apply(&d, &[pair("a.txt", "keep.txt")]).is_err());
        assert!(apply(&d, &[pair("a.txt", "../x.txt")]).is_err());
        assert!(apply(&d, &[pair("a.txt", "")]).is_err());
        assert!(apply(&d, &[pair("a.txt", "x.txt"), pair("keep.txt", "X.TXT")]).is_err());
        assert_eq!(fs::read(d.join("keep.txt")).unwrap(), b"K");
        assert!(d.join("a.txt").exists());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn lists_files_in_natural_order() {
        let d = tmp("list");
        for n in ["img10.jpg", "img2.jpg", "img1.jpg", ".hidden"] {
            fs::write(d.join(n), b"x").unwrap();
        }
        fs::create_dir(d.join("sub")).unwrap();
        let names: Vec<String> = list(d.clone()).unwrap().into_iter().map(|e| e.name).collect();
        assert_eq!(names, vec!["img1.jpg", "img2.jpg", "img10.jpg"]);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn reads_exif_date_from_a_jpeg_header() {
        // Minimal little-endian TIFF: IFD0 with an Exif pointer, Exif IFD with DateTimeOriginal.
        let mut t: Vec<u8> = b"II*\0".to_vec();
        t.extend(8u32.to_le_bytes()); // IFD0 at 8
        t.extend(1u16.to_le_bytes()); // 1 entry
        t.extend(0x8769u16.to_le_bytes());
        t.extend(4u16.to_le_bytes());
        t.extend(1u32.to_le_bytes());
        t.extend(26u32.to_le_bytes()); // Exif IFD at 26
        t.extend(0u32.to_le_bytes()); // next IFD
        t.extend(1u16.to_le_bytes());
        t.extend(0x9003u16.to_le_bytes());
        t.extend(2u16.to_le_bytes());
        t.extend(20u32.to_le_bytes());
        t.extend(44u32.to_le_bytes()); // string at 44
        t.extend(0u32.to_le_bytes());
        t.extend(b"2024:01:02 03:04:05\0");
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE1, 0, 0];
        jpeg.extend(b"Exif\0\0");
        jpeg.extend(&t);
        assert_eq!(exif_from_bytes(&jpeg).as_deref(), Some("2024:01:02 03:04:05"));
        assert_eq!(exif_from_bytes(b"not a picture"), None);
        assert_eq!(exif_from_bytes(&jpeg[..20]), None);
    }
}
