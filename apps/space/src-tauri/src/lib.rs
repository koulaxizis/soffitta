//! Soffitta Disk space: what fills a folder or disk. Biggest folders, biggest files, duplicates.
//! It only reads, with one exception the person asks for: "To the Trash" moves one file or folder from
//! the last scan to the system Trash / Recycle Bin (never a permanent delete), after a confirmation in
//! the window. "Show" opens the file's place in the file manager.

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

/// Duplicates are looked for only among files at least this big.
const DUP_MIN: u64 = 1024 * 1024;
const MAX_ROWS: usize = 200;

#[derive(Default)]
struct Index {
    root: PathBuf,
    files: Vec<(PathBuf, u64)>,
    /// Folder → (bytes, files) of everything under it.
    dirs: HashMap<PathBuf, (u64, u64)>,
    /// Folder → its direct subfolders and files.
    kids: HashMap<PathBuf, Vec<PathBuf>>,
}

#[derive(Default)]
struct State {
    index: Mutex<Option<Index>>,
    busy: AtomicBool,
}

#[cfg(unix)]
fn device(m: &fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    m.dev()
}
#[cfg(not(unix))]
fn device(_: &fs::Metadata) -> u64 {
    0
}

fn is_link(m: &fs::Metadata) -> bool {
    if m.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    false
}

fn build(root: &Path, progress: &mut dyn FnMut(u64, u64)) -> Index {
    let mut ix = Index { root: root.to_path_buf(), ..Default::default() };
    let dev = fs::metadata(root).map(|m| device(&m)).unwrap_or(0);
    let mut stack = vec![root.to_path_buf()];
    let mut seen_bytes = 0u64;
    ix.dirs.insert(root.to_path_buf(), (0, 0));
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(m) = fs::symlink_metadata(&p) else { continue };
            if is_link(&m) || device(&m) != dev {
                continue;
            }
            if m.is_dir() {
                ix.dirs.insert(p.clone(), (0, 0));
                ix.kids.entry(d.clone()).or_default().push(p.clone());
                stack.push(p);
            } else if m.is_file() {
                let size = m.len();
                ix.kids.entry(d.clone()).or_default().push(p.clone());
                // Add to every folder up to the root.
                let mut cur = Some(d.as_path());
                while let Some(c) = cur {
                    if let Some(t) = ix.dirs.get_mut(c) {
                        t.0 += size;
                        t.1 += 1;
                    }
                    if c == root {
                        break;
                    }
                    cur = c.parent();
                }
                ix.files.push((p, size));
                seen_bytes += size;
                if ix.files.len() % 2000 == 0 {
                    progress(ix.files.len() as u64, seen_bytes);
                }
            }
        }
    }
    ix
}

#[derive(Serialize, Clone, Debug, PartialEq)]
struct Row {
    name: String,
    path: String,
    dir: bool,
    bytes: u64,
    files: u64,
}

#[derive(Serialize)]
struct Summary {
    root: String,
    bytes: u64,
    files: u64,
    /// Bytes per kind of file, in the order of KINDS.
    kinds: Vec<(&'static str, u64)>,
}

const KINDS: [&str; 6] = ["video", "images", "music", "docs", "archives", "other"];

/// The kind of a file, from its extension only (the file is not opened).
fn kind(p: &Path) -> usize {
    let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "mp4" | "mkv" | "mov" | "avi" | "wmv" | "webm" | "m4v" | "mpg" | "mpeg" | "3gp" | "flv" | "mts" | "m2ts" | "ts" | "vob" => 0,
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "tif" | "tiff" | "webp" | "heic" | "heif" | "raw" | "cr2" | "cr3" | "nef" | "arw" | "dng" | "orf" | "rw2" | "psd" | "svg" | "avif" => 1,
        "mp3" | "wav" | "flac" | "m4a" | "aac" | "ogg" | "opus" | "wma" | "aif" | "aiff" | "alac" | "mid" | "midi" => 2,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "ods" | "odp" | "txt" | "rtf" | "md" | "csv" | "epub" | "pages" | "numbers" | "key" => 3,
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "iso" | "dmg" | "img" | "cab" => 4,
        _ => 5,
    }
}

fn summary(ix: &Index) -> Summary {
    let (bytes, files) = ix.dirs.get(&ix.root).copied().unwrap_or((0, 0));
    let mut by = [0u64; 6];
    for (p, s) in &ix.files {
        by[kind(p)] += s;
    }
    Summary {
        root: ix.root.to_string_lossy().into_owned(),
        bytes,
        files,
        kinds: KINDS.iter().copied().zip(by).collect(),
    }
}

/// Forget a file or folder (and all under it) after it went to the Trash, so the totals stay right.
fn forget(ix: &mut Index, gone: &Path) {
    let (bytes, files) = match ix.dirs.get(gone) {
        Some(&t) => t,
        None => match ix.files.iter().find(|(p, _)| p == gone) {
            Some((_, s)) => (*s, 1),
            None => return,
        },
    };
    let mut cur = gone.parent();
    while let Some(c) = cur {
        if let Some(t) = ix.dirs.get_mut(c) {
            t.0 = t.0.saturating_sub(bytes);
            t.1 = t.1.saturating_sub(files);
        }
        if c == ix.root {
            break;
        }
        cur = c.parent();
    }
    ix.files.retain(|(p, _)| !p.starts_with(gone));
    ix.dirs.retain(|p, _| !p.starts_with(gone));
    ix.kids.retain(|p, _| !p.starts_with(gone));
    if let Some(parent) = gone.parent() {
        if let Some(v) = ix.kids.get_mut(parent) {
            v.retain(|p| p != gone);
        }
    }
}

fn inside(ix: &Index, p: &Path) -> bool {
    p.starts_with(&ix.root)
}

fn children(ix: &Index, at: &Path) -> Vec<Row> {
    let sizes: HashMap<&Path, u64> = ix.files.iter().map(|(p, s)| (p.as_path(), *s)).collect();
    let mut rows: Vec<Row> = ix
        .kids
        .get(at)
        .map(|v| {
            v.iter()
                .map(|p| {
                    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    match ix.dirs.get(p) {
                        Some(&(bytes, files)) => Row { name, path: p.to_string_lossy().into_owned(), dir: true, bytes, files },
                        None => Row { name, path: p.to_string_lossy().into_owned(), dir: false, bytes: sizes.get(p.as_path()).copied().unwrap_or(0), files: 1 },
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    rows.sort_by(|a, b| b.bytes.cmp(&a.bytes).then(a.name.cmp(&b.name)));
    rows.truncate(MAX_ROWS);
    rows
}

fn biggest(ix: &Index, n: usize) -> Vec<Row> {
    let mut v: Vec<&(PathBuf, u64)> = ix.files.iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.into_iter()
        .take(n)
        .map(|(p, s)| Row {
            name: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            path: p.to_string_lossy().into_owned(),
            dir: false,
            bytes: *s,
            files: 1,
        })
        .collect()
}

#[derive(Serialize, Debug)]
struct Group {
    bytes: u64,
    paths: Vec<String>,
}

fn sha256(p: &Path) -> Option<[u8; 32]> {
    let mut f = File::open(p).ok()?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Some(h.finalize().into())
}

/// Same size first, then the same SHA-256. Groups with the most wasted space first.
fn duplicates(ix: &Index, progress: &mut dyn FnMut(u64, u64)) -> Vec<Group> {
    let mut by_size: HashMap<u64, Vec<&PathBuf>> = HashMap::new();
    for (p, s) in &ix.files {
        if *s >= DUP_MIN {
            by_size.entry(*s).or_default().push(p);
        }
    }
    let todo: Vec<(u64, Vec<&PathBuf>)> = by_size.into_iter().filter(|(_, v)| v.len() > 1).collect();
    let total: u64 = todo.iter().map(|(_, v)| v.len() as u64).sum();
    let mut done = 0u64;
    let mut groups = Vec::new();
    for (size, paths) in todo {
        let mut by_hash: HashMap<[u8; 32], Vec<String>> = HashMap::new();
        for p in paths {
            if let Some(h) = sha256(p) {
                by_hash.entry(h).or_default().push(p.to_string_lossy().into_owned());
            }
            done += 1;
            progress(done, total);
        }
        for (_, mut v) in by_hash {
            if v.len() > 1 {
                v.sort();
                groups.push(Group { bytes: size, paths: v });
            }
        }
    }
    groups.sort_by_key(|g| std::cmp::Reverse(g.bytes * (g.paths.len() as u64 - 1)));
    groups.truncate(MAX_ROWS);
    groups
}

#[derive(Serialize, Clone)]
struct Progress {
    stage: &'static str,
    a: u64,
    b: u64,
}

fn emitter<'a>(app: &'a AppHandle, stage: &'static str) -> impl FnMut(u64, u64) + 'a {
    let mut last = Instant::now();
    move |a, b| {
        if last.elapsed().as_millis() >= 150 {
            let _ = app.emit("space", Progress { stage, a, b });
            last = Instant::now();
        }
    }
}

#[tauri::command]
async fn scan(root: PathBuf, app: AppHandle) -> Result<Summary, String> {
    let state = app.state::<State>();
    if state.busy.swap(true, Ordering::SeqCst) {
        return Err("busy".into());
    }
    let app2 = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        let root = canon(&root).map_err(|e| e.to_string())?;
        if !root.is_dir() {
            return Err("not a folder".to_string());
        }
        let mut p = emitter(&app2, "scan");
        Ok(build(&root, &mut p))
    })
    .await
    .map_err(|e| e.to_string())
    .and_then(|r| r);
    state.busy.store(false, Ordering::SeqCst);
    let ix = res?;
    let summary = summary(&ix);
    *state.index.lock().map_err(|_| "busy")? = Some(ix);
    Ok(summary)
}

#[tauri::command]
fn list(at: PathBuf, state: tauri::State<'_, State>) -> Result<Vec<Row>, String> {
    let g = state.index.lock().map_err(|_| "busy")?;
    let ix = g.as_ref().ok_or("no scan")?;
    if !inside(ix, &at) {
        return Err("outside".into());
    }
    Ok(children(ix, &at))
}

#[tauri::command]
fn largest(state: tauri::State<'_, State>) -> Result<Vec<Row>, String> {
    let g = state.index.lock().map_err(|_| "busy")?;
    Ok(biggest(g.as_ref().ok_or("no scan")?, MAX_ROWS))
}

#[tauri::command]
async fn find_duplicates(app: AppHandle) -> Result<Vec<Group>, String> {
    let state = app.state::<State>();
    if state.busy.swap(true, Ordering::SeqCst) {
        return Err("busy".into());
    }
    let app2 = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        let st = app2.state::<State>();
        let g = st.index.lock().map_err(|_| "busy".to_string())?;
        let ix = g.as_ref().ok_or("no scan".to_string())?;
        let mut p = emitter(&app2, "dups");
        Ok::<_, String>(duplicates(ix, &mut p))
    })
    .await
    .map_err(|e| e.to_string())
    .and_then(|r| r);
    state.busy.store(false, Ordering::SeqCst);
    res
}

/// The full, real path, written the way people know it: on Windows without the `\\?\`
/// prefix that canonicalize() adds (it showed up in the list).
fn canon(p: &Path) -> std::io::Result<PathBuf> {
    Ok(plain(fs::canonicalize(p)?))
}

fn plain(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix("\\\\?\\UNC\\") {
        return PathBuf::from(format!("\\\\{rest}"));
    }
    if let Some(rest) = s.strip_prefix("\\\\?\\") {
        if rest.as_bytes().get(1) == Some(&b':') {
            return PathBuf::from(rest);
        }
    }
    p
}

/// Opens the file manager at a file or folder from the last scan.
#[tauri::command]
fn show(path: PathBuf, app: AppHandle) -> Result<(), String> {
    // Canonical, so "folder/../.." cannot step outside the scanned folder.
    let path = canon(&path).map_err(|e| e.to_string())?;
    {
        let st = app.state::<State>();
        let g = st.index.lock().map_err(|_| "busy")?;
        let ix = g.as_ref().ok_or("no scan")?;
        if !inside(ix, &path) {
            return Err("outside".into());
        }
    }
    app.opener().reveal_item_in_dir(&path).map_err(|e| e.to_string())
}

/// Moves one file or folder of the last scan to the system Trash (the window asked first).
/// Never the scanned folder itself, never anything outside it, never a permanent delete.
#[tauri::command]
fn to_trash(path: PathBuf, state: tauri::State<'_, State>) -> Result<Summary, String> {
    if state.busy.load(Ordering::SeqCst) {
        return Err("busy".into());
    }
    let mut g = state.index.lock().map_err(|_| "busy")?;
    let ix = g.as_mut().ok_or("no scan")?;
    // The path must be one the scan listed, exactly as listed: no "..", no links, not the root.
    let known = ix.dirs.contains_key(&path) || ix.files.iter().any(|(p, _)| p == &path);
    if !known || path == ix.root || !inside(ix, &path) {
        return Err("outside".into());
    }
    let m = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
    if is_link(&m) {
        return Err("link".into());
    }
    // Windows: the scan keeps \\?\ paths; the Recycle Bin wants the plain form.
    trash::delete(dunce::simplified(&path)).map_err(|e| e.to_string())?;
    forget(ix, &path);
    Ok(summary(ix))
}

#[tauri::command]
async fn pick_folder(app: AppHandle) -> Option<String> {
    let picked = app.dialog().file().blocking_pick_folder()?;
    picked.as_path().map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn home_folder() -> Option<String> {
    let key = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(key).map(|h| PathBuf::from(h).to_string_lossy().into_owned())
}

/// Portable: settings live in a small JSON file next to the app.
const SETTINGS_FILE: &str = "soffitta-space.json";
const SETTINGS_MAX: usize = 64 * 1024;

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
        .plugin(tauri_plugin_opener::init())
        .manage(State::default())
        .setup(|app| {
            window::setup(app.handle(), settings_path());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window::win_ready,
            window::win_zoom,
            window::win_theme,
            window::report_problem,
            dropped_folder,
            scan,
            list,
            largest,
            find_duplicates,
            show,
            to_trash,
            pick_folder,
            home_folder,
            load_settings,
            save_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Disk space");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_lose_the_long_path_prefix() {
        assert_eq!(plain(PathBuf::from(r"\\?\C:\Users\x")), PathBuf::from(r"C:\Users\x"));
        assert_eq!(plain(PathBuf::from(r"\\?\UNC\server\share")), PathBuf::from(r"\\server\share"));
        assert_eq!(plain(PathBuf::from("/home/x")), PathBuf::from("/home/x"));
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("soffitta-space-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        fs::canonicalize(&d).unwrap()
    }

    #[test]
    fn folders_add_up_and_sort_biggest_first() {
        let d = tmp("tally");
        fs::create_dir_all(d.join("big/inner")).unwrap();
        fs::create_dir_all(d.join("small")).unwrap();
        fs::write(d.join("big/inner/a.bin"), vec![0u8; 3000]).unwrap();
        fs::write(d.join("big/b.bin"), vec![0u8; 1000]).unwrap();
        fs::write(d.join("small/c.bin"), vec![0u8; 10]).unwrap();
        fs::write(d.join("top.txt"), vec![0u8; 500]).unwrap();
        let ix = build(&d, &mut |_, _| {});
        assert_eq!(ix.dirs[&d], (4510, 4));
        let rows = children(&ix, &d);
        assert_eq!(rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), vec!["big", "top.txt", "small"]);
        assert_eq!((rows[0].bytes, rows[0].files, rows[0].dir), (4000, 2, true));
        assert_eq!(biggest(&ix, 1)[0].name, "a.bin");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn duplicates_need_same_content_not_just_same_size() {
        let d = tmp("dups");
        let mb = DUP_MIN as usize;
        fs::write(d.join("one.bin"), vec![1u8; mb]).unwrap();
        fs::write(d.join("two.bin"), vec![1u8; mb]).unwrap();
        fs::write(d.join("other.bin"), vec![2u8; mb]).unwrap();
        fs::write(d.join("tiny1"), b"x").unwrap();
        fs::write(d.join("tiny2"), b"x").unwrap();
        let ix = build(&d, &mut |_, _| {});
        let g = duplicates(&ix, &mut |_, _| {});
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].paths.len(), 2);
        assert!(g[0].paths[0].ends_with("one.bin") && g[0].paths[1].ends_with("two.bin"));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn kinds_come_from_the_extension() {
        assert_eq!(KINDS[kind(Path::new("a/Holiday.MP4"))], "video");
        assert_eq!(KINDS[kind(Path::new("b.jpeg"))], "images");
        assert_eq!(KINDS[kind(Path::new("c.flac"))], "music");
        assert_eq!(KINDS[kind(Path::new("d.pdf"))], "docs");
        assert_eq!(KINDS[kind(Path::new("e.iso"))], "archives");
        assert_eq!(KINDS[kind(Path::new("Makefile"))], "other");
    }

    #[test]
    fn forgetting_a_folder_fixes_every_total() {
        let d = tmp("forget");
        fs::create_dir_all(d.join("a/b")).unwrap();
        fs::write(d.join("a/b/x.mp4"), vec![0u8; 700]).unwrap();
        fs::write(d.join("a/y.jpg"), vec![0u8; 200]).unwrap();
        fs::write(d.join("z.txt"), vec![0u8; 100]).unwrap();
        let mut ix = build(&d, &mut |_, _| {});
        forget(&mut ix, &d.join("a/b"));
        assert_eq!(ix.dirs[&d], (300, 2));
        assert_eq!(ix.dirs[&d.join("a")], (200, 1));
        assert!(!ix.dirs.contains_key(&d.join("a/b")));
        assert_eq!(children(&ix, &d.join("a")).len(), 1);
        let s = summary(&ix);
        assert_eq!(s.kinds[0], ("video", 0));
        assert_eq!(s.kinds[1], ("images", 200));
        forget(&mut ix, &d.join("z.txt"));
        assert_eq!(ix.dirs[&d], (200, 1));
        assert_eq!(children(&ix, &d).len(), 1);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn paths_outside_the_scan_are_refused() {
        let d = tmp("inside");
        let ix = build(&d, &mut |_, _| {});
        assert!(inside(&ix, &d.join("x")));
        assert!(!inside(&ix, Path::new("/")));
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_not_followed() {
        let d = tmp("link");
        std::os::unix::fs::symlink("/", d.join("root-link")).unwrap();
        let ix = build(&d, &mut |_, _| {});
        assert_eq!(ix.files.len(), 0);
        fs::remove_dir_all(&d).unwrap();
    }
}
