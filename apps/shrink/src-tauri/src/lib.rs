//! Soffitta Image shrinker: smaller copies of pictures, next to the originals, without the
//! hidden location and camera details. The originals never change.
//!
//! Shared spec with orOS: Claude/Κοινό/shared/soffitta-oros/shrink.md. The picture work happens
//! in the window with orOS's own `shrink-core.js` (ui/vendor, unchanged); Rust only lists the
//! pictures you chose, reads them, and writes each new copy under a free name.

use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

/// Files over 200 MB are skipped (shrink.md).
const MAX_BYTES: u64 = 200 * 1024 * 1024;
const PICTURES: [&str; 8] = ["jpg", "jpeg", "jfif", "png", "webp", "gif", "bmp", "avif"];
const OUTPUTS: [&str; 3] = ["jpg", "webp", "png"];
const MAX_LIST: usize = 2000;

/// Only files the person chose can be read, and new files go only next to them.
#[derive(Default)]
struct Allowed {
    read: Mutex<HashSet<PathBuf>>,
    written: Mutex<HashSet<PathBuf>>,
}

#[derive(serde::Serialize)]
struct Pic {
    path: String,
    name: String,
    size: f64,
    /// Over 200 MB: listed but skipped.
    big: bool,
}

fn ext_of(p: &Path) -> String {
    p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase()
}

fn is_picture(p: &Path) -> bool {
    PICTURES.contains(&ext_of(p).as_str())
}

/// Plain picture files (no links); a folder adds the pictures directly inside it.
fn collect(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for p in paths {
        let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
        if meta.is_file() && is_picture(&p) {
            out.push(p);
        } else if meta.is_dir() {
            if let Ok(rd) = std::fs::read_dir(&p) {
                let mut inside: Vec<PathBuf> = rd
                    .flatten()
                    .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
                    .map(|e| e.path())
                    .filter(|q| is_picture(q) && !q.file_name().and_then(|n| n.to_str()).unwrap_or(".").starts_with('.'))
                    .collect();
                inside.sort();
                out.extend(inside);
            }
        }
        if out.len() >= MAX_LIST {
            out.truncate(MAX_LIST);
            break;
        }
    }
    out
}

fn remember(paths: Vec<PathBuf>, allowed: &Allowed) -> Vec<Pic> {
    let mut read = allowed.read.lock().unwrap_or_else(|e| e.into_inner());
    let mut out = Vec::new();
    for p in collect(paths) {
        let Ok(canon) = dunce::canonicalize(&p) else { continue };
        let size = std::fs::metadata(&canon).map(|m| m.len()).unwrap_or(0);
        read.insert(canon.clone());
        out.push(Pic {
            name: canon.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            path: canon.to_string_lossy().into_owned(),
            size: size as f64,
            big: size > MAX_BYTES,
        });
    }
    out
}

#[tauri::command]
async fn pick_files(app: AppHandle, allowed: tauri::State<'_, Allowed>) -> Result<Vec<Pic>, String> {
    let picked = app.dialog().file().add_filter("Pictures", &PICTURES).blocking_pick_files().unwrap_or_default();
    let paths = picked.iter().filter_map(|f| f.as_path().map(Path::to_path_buf)).collect();
    Ok(remember(paths, &allowed))
}

/// Files or folders dropped on the window.
#[tauri::command]
fn add_paths(paths: Vec<String>, allowed: tauri::State<'_, Allowed>) -> Vec<Pic> {
    remember(paths.into_iter().take(MAX_LIST).map(PathBuf::from).collect(), &allowed)
}

fn allowed_original(path: &str, allowed: &Allowed) -> Result<PathBuf, String> {
    let canon = dunce::canonicalize(path).map_err(|e| e.to_string())?;
    if !allowed.read.lock().map_err(|_| "busy")?.contains(&canon) {
        return Err("not chosen".into());
    }
    Ok(canon)
}

/// The bytes of a chosen picture.
#[tauri::command]
fn read(path: String, allowed: tauri::State<'_, Allowed>) -> Result<Response, String> {
    let p = allowed_original(&path, &allowed)?;
    if std::fs::metadata(&p).map_err(|e| e.to_string())?.len() > MAX_BYTES {
        return Err("too large".into());
    }
    std::fs::read(&p).map(Response::new).map_err(|e| e.to_string())
}

/// A name the window may ask for: one plain file name with an output extension.
fn valid_name(name: &str) -> bool {
    let p = Path::new(name);
    !name.is_empty()
        && name.len() <= 240
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ':', '\0'])
        && p.file_name().map(|n| n == name).unwrap_or(false)
        && OUTPUTS.contains(&ext_of(p).as_str())
}

/// "Beach (small).jpg", then "Beach (small) 2.jpg", "… 3.jpg": the first free one.
fn free_name(dir: &Path, name: &str) -> Option<PathBuf> {
    let first = dir.join(name);
    if !first.exists() {
        return Some(first);
    }
    let p = Path::new(name);
    let stem = p.file_stem()?.to_string_lossy();
    let ext = ext_of(p);
    (2..1000).map(|n| dir.join(format!("{stem} {n}.{ext}"))).find(|c| !c.exists())
}

fn header(req: &Request<'_>, key: &str) -> Result<String, String> {
    let raw = req.headers().get(key).and_then(|v| v.to_str().ok()).ok_or("missing header")?;
    percent_encoding::percent_decode_str(raw).decode_utf8().map(|s| s.into_owned()).map_err(|e| e.to_string())
}

/// The only sub-folders the copies may go into ("Small" in English, "Μικρές" in Greek).
const FOLDERS: [&str; 2] = ["Small", "Μικρές"];

/// Where the copy goes: next to the original, or in its "Small" folder (made when needed).
fn out_dir(orig: &Path, folder: &str) -> Result<PathBuf, String> {
    let dir = orig.parent().ok_or("no folder")?;
    if folder.is_empty() {
        return Ok(dir.to_path_buf());
    }
    if !FOLDERS.contains(&folder) {
        return Err("bad folder".into());
    }
    let sub = dir.join(folder);
    std::fs::create_dir_all(&sub).map_err(|e| e.to_string())?;
    Ok(sub)
}

/// Writes the new copy next to its original or in its "Small" folder (headers x-orig, x-name,
/// x-folder; body = the bytes). Never overwrites: a taken name gets a number.
#[tauri::command]
fn save(request: Request<'_>, allowed: tauri::State<'_, Allowed>) -> Result<String, String> {
    let orig = allowed_original(&header(&request, "x-orig")?, &allowed)?;
    let name = header(&request, "x-name")?;
    if !valid_name(&name) {
        return Err("bad name".into());
    }
    let InvokeBody::Raw(bytes) = request.body() else { return Err("no picture".into()) };
    if bytes.is_empty() || bytes.len() as u64 > MAX_BYTES {
        return Err("bad picture".into());
    }
    let folder = header(&request, "x-folder").unwrap_or_default();
    let dir = out_dir(&orig, &folder)?;
    let dir = dir.as_path();
    let mut tries = 0;
    loop {
        let target = free_name(dir, &name).ok_or("no free name")?;
        match OpenOptions::new().write(true).create_new(true).open(&target) {
            Ok(mut f) => {
                if let Err(e) = f.write_all(bytes).and_then(|_| f.sync_all()) {
                    drop(f);
                    let _ = std::fs::remove_file(&target);
                    return Err(e.to_string());
                }
                allowed.written.lock().map_err(|_| "busy")?.insert(target.clone());
                return Ok(target.to_string_lossy().into_owned());
            }
            // Someone took the name a moment ago: try the next one.
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && tries < 5 => tries += 1,
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// Shows a new copy in the file manager.
#[tauri::command]
fn reveal(app: AppHandle, path: String, allowed: tauri::State<'_, Allowed>) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !allowed.written.lock().map_err(|_| "busy")?.contains(&p) {
        return Err("unknown file".into());
    }
    app.opener().reveal_item_in_dir(p).map_err(|e| e.to_string())
}

/// Portable: settings live in a small JSON file next to the app.
const SETTINGS_FILE: &str = "soffitta-shrink.json";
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
    if json.len() > SETTINGS_MAX {
        return Err("too large".into());
    }
    serde_json::from_str::<serde_json::Value>(&json).map_err(|e| e.to_string())?;
    let path = portable_dir().ok_or("no folder")?.join(SETTINGS_FILE);
    std::fs::write(&path, crate::window::carry(&path, &json)).map_err(|e| e.to_string())
}

mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Allowed::default())
        .setup(|app| {
            window::setup(app.handle(), settings_path());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window::win_ready,
            window::win_zoom,
            window::win_theme,
            window::report_problem,
            pick_files,
            add_paths,
            read,
            save,
            reveal,
            load_settings,
            save_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Image shrinker");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("soffitta-shrink-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn names_must_be_plain_files_with_an_output_type() {
        assert!(valid_name("Beach (small).jpg"));
        assert!(valid_name("Παραλία (small).webp"));
        assert!(!valid_name("../Beach.jpg"));
        assert!(!valid_name("a/b.jpg"));
        assert!(!valid_name("a\\b.jpg"));
        assert!(!valid_name(".hidden.jpg"));
        assert!(!valid_name("Beach.exe"));
        assert!(!valid_name(""));
    }

    #[test]
    fn copies_go_next_to_the_original_or_into_small_only() {
        let d = temp("folder");
        let orig = d.join("a.jpg");
        assert_eq!(out_dir(&orig, "").unwrap(), d);
        assert_eq!(out_dir(&orig, "Μικρές").unwrap(), d.join("Μικρές"));
        assert!(d.join("Μικρές").is_dir());
        assert!(out_dir(&orig, "..").is_err());
        assert!(out_dir(&orig, "x/../../y").is_err());
    }

    #[test]
    fn a_taken_name_gets_the_next_number() {
        let d = temp("free");
        assert_eq!(free_name(&d, "B (small).jpg").unwrap(), d.join("B (small).jpg"));
        std::fs::write(d.join("B (small).jpg"), b"x").unwrap();
        assert_eq!(free_name(&d, "B (small).jpg").unwrap(), d.join("B (small) 2.jpg"));
        std::fs::write(d.join("B (small) 2.jpg"), b"x").unwrap();
        assert_eq!(free_name(&d, "B (small).jpg").unwrap(), d.join("B (small) 3.jpg"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn folders_add_only_their_pictures() {
        let d = temp("collect");
        for n in ["a.JPG", "b.png", "notes.txt", ".hidden.jpg"] {
            std::fs::write(d.join(n), b"x").unwrap();
        }
        std::fs::create_dir(d.join("inner")).unwrap();
        std::fs::write(d.join("inner").join("c.jpg"), b"x").unwrap();
        let got: Vec<String> =
            collect(vec![d.clone()]).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(got, vec!["a.JPG", "b.png"]);
        assert!(collect(vec![d.join("notes.txt")]).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn only_chosen_files_can_be_read() {
        let d = temp("allowed");
        std::fs::write(d.join("a.jpg"), b"x").unwrap();
        std::fs::write(d.join("secret.jpg"), b"x").unwrap();
        let allowed = Allowed::default();
        let pics = remember(vec![d.join("a.jpg")], &allowed);
        assert_eq!(pics.len(), 1);
        assert!(allowed_original(&pics[0].path, &allowed).is_ok());
        assert!(allowed_original(d.join("secret.jpg").to_str().unwrap(), &allowed).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
