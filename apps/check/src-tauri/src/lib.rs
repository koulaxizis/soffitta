//! Soffitta File check: the checksum of a file (SHA-256, or MD5 / SHA-1 / SHA-512 when the
//! checksum you paste is one of those), to see if a download is the right, whole file.
//!
//! Shared spec with orOS: Claude/Κοινό/shared/soffitta-oros/checksum.md. Reading a pasted
//! checksum and comparing it is orOS's own `hash-core.js` (ui/vendor, unchanged); the hashing
//! itself is native here (much faster on big files), in 8 MB parts with progress and Stop.
//! The file is only read, never changed.

use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tauri_plugin_dialog::DialogExt;

const PART: usize = 8 * 1024 * 1024;

#[derive(serde::Serialize)]
struct FileInfo {
    path: String,
    name: String,
    size: f64,
}

fn info(p: &Path) -> Option<FileInfo> {
    let meta = std::fs::metadata(p).ok()?;
    if !meta.is_file() {
        return None;
    }
    Some(FileInfo {
        path: p.to_string_lossy().into_owned(),
        name: p.file_name()?.to_string_lossy().into_owned(),
        size: meta.len() as f64,
    })
}

#[tauri::command]
async fn pick_file(app: AppHandle) -> Option<FileInfo> {
    let picked = app.dialog().file().blocking_pick_file()?;
    info(picked.as_path()?)
}

/// A checksum list (SHA256SUMS.txt and the like), up to 1 MB, picked by the person. Read-only.
#[tauri::command]
async fn pick_sums(app: AppHandle) -> Result<Option<String>, String> {
    let Some(picked) = app.dialog().file().blocking_pick_file() else { return Ok(None) };
    let path = picked.as_path().ok_or("not a file")?.to_path_buf();
    read_sums(&path).map(Some)
}

fn read_sums(path: &std::path::Path) -> Result<String, String> {
    let m = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !m.is_file() || m.len() > 1024 * 1024 {
        return Err("too large".into());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    String::from_utf8(bytes).map_err(|_| "not text".into())
}

/// A file dropped on the window (the first one that is a file).
#[tauri::command]
fn file_info(paths: Vec<String>) -> Option<FileInfo> {
    paths.iter().take(100).find_map(|p| info(&PathBuf::from(p)))
}

/// One running hash at a time; a new one stops the old.
#[derive(Default)]
struct Job {
    stop: Mutex<Option<Arc<AtomicBool>>>,
    id: AtomicU64,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Hashes everything `r` gives, calling `progress(done)` after each part, until `stop` is set.
fn hash_reader<R: Read>(
    mut r: R,
    algo: &str,
    stop: &AtomicBool,
    mut progress: impl FnMut(u64),
) -> Result<String, String> {
    enum H {
        Md5(Md5),
        Sha1(Sha1),
        Sha256(Sha256),
        Sha512(Sha512),
    }
    let mut h = match algo {
        "md5" => H::Md5(Md5::new()),
        "sha1" => H::Sha1(Sha1::new()),
        "sha256" => H::Sha256(Sha256::new()),
        "sha512" => H::Sha512(Sha512::new()),
        _ => return Err("unknown algorithm".into()),
    };
    let mut buf = vec![0u8; PART];
    let mut done = 0u64;
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err("stopped".into());
        }
        let n = match r.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.to_string()),
        };
        let part = &buf[..n];
        match &mut h {
            H::Md5(x) => x.update(part),
            H::Sha1(x) => x.update(part),
            H::Sha256(x) => x.update(part),
            H::Sha512(x) => x.update(part),
        }
        done += n as u64;
        progress(done);
    }
    Ok(match h {
        H::Md5(x) => hex(&x.finalize()),
        H::Sha1(x) => hex(&x.finalize()),
        H::Sha256(x) => hex(&x.finalize()),
        H::Sha512(x) => hex(&x.finalize()),
    })
}

#[derive(Clone, serde::Serialize)]
struct Progress {
    id: u64,
    done: f64,
    total: f64,
}

/// The checksum of a file, with "progress" events (about 10 a second).
#[tauri::command]
async fn hash(app: AppHandle, path: String, algo: String, job: tauri::State<'_, Job>) -> Result<String, String> {
    let stop = Arc::new(AtomicBool::new(false));
    if let Some(old) = job.stop.lock().map_err(|_| "busy")?.replace(stop.clone()) {
        old.store(true, Ordering::Relaxed);
    }
    let id = job.id.fetch_add(1, Ordering::Relaxed) + 1;
    let total = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
    let file = std::fs::File::open(&path).map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut last = Instant::now();
        hash_reader(std::io::BufReader::with_capacity(PART, file), &algo, &stop, |done| {
            if last.elapsed() >= Duration::from_millis(100) || done >= total {
                last = Instant::now();
                let _ = app.emit("progress", Progress { id, done: done as f64, total: total as f64 });
            }
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn stop(job: tauri::State<'_, Job>) {
    if let Ok(slot) = job.stop.lock() {
        if let Some(s) = slot.as_ref() {
            s.store(true, Ordering::Relaxed);
        }
    }
}

/// Folder check: the folder the person picked or dropped (the only one these commands touch).
#[derive(Default)]
struct Folder(Mutex<Option<PathBuf>>);

const MAX_FILES: usize = 10_000;
const SUMS_NAMES: [&str; 3] = ["SHA256SUMS.txt", "SHA256SUMS", "sha256sums.txt"];

#[derive(serde::Serialize)]
struct FolderInfo {
    name: String,
    files: usize,
    /// The folder's own SHA256SUMS list, when it has one.
    sums: Option<String>,
}

/// Every file under `dir` (sub-folders too, no links), as "a/b.txt" paths, sorted.
/// The checksum lists themselves are left out.
fn files_in(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            let p = e.path();
            if ft.is_dir() {
                todo.push(p);
            } else if ft.is_file() {
                let Ok(rel) = p.strip_prefix(dir) else { continue };
                let rel = rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
                if !SUMS_NAMES.iter().any(|n| rel.eq_ignore_ascii_case(n)) && !rel.starts_with("SHA256SUMS ") {
                    out.push(rel);
                }
            }
            if out.len() >= MAX_FILES {
                break;
            }
        }
    }
    out.sort();
    out
}

fn folder_info(dir: &Path) -> Option<FolderInfo> {
    if !dir.is_dir() {
        return None;
    }
    let sums = SUMS_NAMES.iter().map(|n| dir.join(n)).find(|p| p.is_file()).and_then(|p| read_sums(&p).ok());
    Some(FolderInfo {
        name: dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| dir.to_string_lossy().into_owned()),
        files: files_in(dir).len(),
        sums,
    })
}

#[tauri::command]
async fn pick_folder(app: AppHandle, folder: tauri::State<'_, Folder>) -> Result<Option<FolderInfo>, String> {
    let Some(picked) = app.dialog().file().blocking_pick_folder() else { return Ok(None) };
    let dir = picked.as_path().ok_or("not a folder")?.to_path_buf();
    let info = folder_info(&dir);
    if info.is_some() {
        *folder.0.lock().map_err(|_| "busy")? = Some(dir);
    }
    Ok(info)
}

/// A folder dropped on the window.
#[tauri::command]
fn drop_folder(paths: Vec<String>, folder: tauri::State<'_, Folder>) -> Result<Option<FolderInfo>, String> {
    let Some(dir) = paths.iter().take(100).map(PathBuf::from).find(|p| p.is_dir()) else { return Ok(None) };
    let info = folder_info(&dir);
    *folder.0.lock().map_err(|_| "busy")? = Some(dir);
    Ok(info)
}

#[derive(serde::Serialize)]
struct Entry {
    path: String,
    sha256: String,
}

/// SHA-256 of every file in the chosen folder, with "folder-progress" events (files done / all).
#[tauri::command]
async fn hash_folder(app: AppHandle, job: tauri::State<'_, Job>, folder: tauri::State<'_, Folder>) -> Result<Vec<Entry>, String> {
    let dir = folder.0.lock().map_err(|_| "busy")?.clone().ok_or("no folder")?;
    let stop = Arc::new(AtomicBool::new(false));
    if let Some(old) = job.stop.lock().map_err(|_| "busy")?.replace(stop.clone()) {
        old.store(true, Ordering::Relaxed);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let files = files_in(&dir);
        let total = files.len();
        let mut out = Vec::with_capacity(total);
        for (i, rel) in files.into_iter().enumerate() {
            let _ = app.emit("folder-progress", (i, total));
            let sha256 = match std::fs::File::open(dir.join(&rel)) {
                Ok(f) => hash_reader(std::io::BufReader::with_capacity(PART, f), "sha256", &stop, |_| {})?,
                Err(_) => String::new(),
            };
            out.push(Entry { path: rel, sha256 });
        }
        let _ = app.emit("folder-progress", (total, total));
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The SHA256SUMS text for these entries ("hex  path", the usual sha256sum form).
fn sums_text(entries: &[(String, String)]) -> String {
    entries.iter().filter(|(_, h)| h.len() == 64).map(|(p, h)| format!("{h}  {p}\n")).collect()
}

/// Writes SHA256SUMS.txt into the chosen folder. Never overwrites: a taken name gets a number.
#[tauri::command]
fn write_sums(entries: Vec<(String, String)>, folder: tauri::State<'_, Folder>) -> Result<String, String> {
    let dir = folder.0.lock().map_err(|_| "busy")?.clone().ok_or("no folder")?;
    if entries.is_empty() || entries.len() > MAX_FILES {
        return Err("nothing to write".into());
    }
    if entries.iter().any(|(p, h)| p.contains(['\n', '\r']) || !h.chars().all(|c| c.is_ascii_hexdigit())) {
        return Err("bad line".into());
    }
    write_new(&dir, &sums_text(&entries))
}

fn write_new(dir: &Path, text: &str) -> Result<String, String> {
    use std::io::Write;
    for n in 1..100 {
        let name = if n == 1 { "SHA256SUMS.txt".to_string() } else { format!("SHA256SUMS {n}.txt") };
        let target = dir.join(&name);
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&target) {
            Ok(mut f) => {
                f.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
                return Ok(name);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("no free name".into())
}

/// Portable: settings live in a small JSON file next to the app.
const SETTINGS_FILE: &str = "soffitta-check.json";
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
        .manage(Job::default())
        .manage(Folder::default())
        .setup(|app| {
            window::setup(app.handle(), settings_path());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window::win_ready,
            window::win_zoom,
            window::win_theme,
            window::report_problem,
            pick_sums,
            pick_file,
            file_info,
            hash,
            stop,
            pick_folder,
            drop_folder,
            hash_folder,
            write_sums,
            load_settings,
            save_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta File check");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(data: &[u8], algo: &str) -> String {
        hash_reader(data, algo, &AtomicBool::new(false), |_| {}).unwrap()
    }

    #[test]
    fn checksum_lists_must_be_small_text() {
        let d = std::env::temp_dir().join(format!("soffitta-check-sums-{}", std::process::id()));
        std::fs::write(&d, "abc  file.iso\n").unwrap();
        assert_eq!(read_sums(&d).unwrap(), "abc  file.iso\n");
        std::fs::write(&d, vec![0xffu8, 0xfe, 0x00]).unwrap();
        assert!(read_sums(&d).is_err());
        std::fs::write(&d, vec![b'a'; 1024 * 1024 + 1]).unwrap();
        assert!(read_sums(&d).is_err());
        std::fs::remove_file(&d).unwrap();
    }

    #[test]
    fn known_vectors() {
        assert_eq!(h(b"abc", "md5"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(h(b"abc", "sha1"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(h(b"abc", "sha256"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(
            h(b"abc", "sha512"),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
        assert_eq!(h(b"", "sha256"), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert!(hash_reader(&b"abc"[..], "crc32", &AtomicBool::new(false), |_| {}).is_err());
    }

    #[test]
    fn many_parts_give_the_same_checksum() {
        // Over two 8 MB parts.
        let data: Vec<u8> = (0..(PART * 2 + 12345)).map(|i| (i % 251) as u8).collect();
        let mut seen = Vec::new();
        let got = hash_reader(&data[..], "sha256", &AtomicBool::new(false), |d| seen.push(d)).unwrap();
        assert_eq!(got, hex(&Sha256::digest(&data)));
        assert_eq!(*seen.last().unwrap(), data.len() as u64);
        assert!(seen.len() >= 3);
    }

    #[test]
    fn stop_ends_it() {
        let stop = AtomicBool::new(true);
        assert_eq!(hash_reader(&b"abc"[..], "sha256", &stop, |_| {}), Err("stopped".into()));
    }

    #[test]
    fn a_folder_lists_its_files_and_gets_a_new_sums_file() {
        let d = std::env::temp_dir().join(format!("soffitta-check-folder-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sub")).unwrap();
        std::fs::write(d.join("a.txt"), b"abc").unwrap();
        std::fs::write(d.join("sub/b.txt"), b"").unwrap();
        assert_eq!(files_in(&d), vec!["a.txt", "sub/b.txt"]);
        let info = folder_info(&d).unwrap();
        assert_eq!((info.files, info.sums.is_none()), (2, true));
        let text = sums_text(&[("a.txt".into(), h(b"abc", "sha256"))]);
        assert_eq!(write_new(&d, &text).unwrap(), "SHA256SUMS.txt");
        assert_eq!(write_new(&d, &text).unwrap(), "SHA256SUMS 2.txt");
        // the lists are not files to check
        assert_eq!(files_in(&d), vec!["a.txt", "sub/b.txt"]);
        assert_eq!(folder_info(&d).unwrap().sums.unwrap(), text);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn folders_are_not_files() {
        assert!(info(&std::env::temp_dir()).is_none());
        assert!(file_info(vec![std::env::temp_dir().to_string_lossy().into_owned()]).is_none());
    }
}
