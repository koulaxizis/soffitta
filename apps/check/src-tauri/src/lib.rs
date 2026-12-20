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
    std::fs::write(path, json).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Job::default())
        .invoke_handler(tauri::generate_handler![pick_sums, pick_file, file_info, hash, stop, load_settings, save_settings])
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
    fn folders_are_not_files() {
        assert!(info(&std::env::temp_dir()).is_none());
        assert!(file_info(vec![std::env::temp_dir().to_string_lossy().into_owned()]).is_none());
    }
}
