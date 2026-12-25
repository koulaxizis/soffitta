//! Soffitta Secure delete: deletes files so they cannot be brought back with an undelete tool.
//! Each file is overwritten once with random data, flushed to the disk, emptied, renamed to a
//! random name and then deleted. Folders: every file inside the same way, then the empty
//! folders. Links are removed, never followed.
//!
//! Safety: the window first lists what was chosen; only the ticked items are deleted, after a
//! second, explicit confirmation. Whole disks, the home folder (or a folder that holds it) and
//! the system's own folders are refused outright.
//!
//! Honest limit (said in the window too): SSDs, USB sticks and memory cards move data around
//! internally, so an old copy may survive in a block the system cannot reach. Full-disk
//! encryption (BitLocker, FileVault, LUKS) is the real answer there.

mod disk;
mod settings;
mod trash;

use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tauri_plugin_dialog::DialogExt;

const BLOCK: usize = 1024 * 1024;
/// A folder with more files than this is refused (so a wrong drop cannot empty a whole tree).
const MAX_FILES: u64 = 50_000;

#[derive(serde::Serialize, Clone, Debug)]
struct Item {
    path: String,
    name: String,
    dir: bool,
    files: u64,
    size: f64,
    /// Why it cannot be deleted here ("system", "home", "big", "missing"), or empty.
    refused: String,
}

fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// Folders of the system itself, never touched.
fn system_roots() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for var in ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData", "ProgramW6432"] {
            if let Some(p) = std::env::var_os(var) {
                v.push(PathBuf::from(p));
            }
        }
    } else {
        for p in ["/bin", "/boot", "/dev", "/etc", "/lib", "/lib32", "/lib64", "/opt", "/proc", "/root", "/run", "/sbin", "/snap", "/sys", "/usr", "/var", "/System", "/Library", "/Applications", "/private", "/Volumes"] {
            v.push(PathBuf::from(p));
        }
    }
    v
}

fn normal_parts(p: &Path) -> usize {
    p.components().filter(|c| matches!(c, Component::Normal(_))).count()
}

/// Why `p` (already made absolute) must not be deleted, or None.
fn refusal(p: &Path, home: Option<&Path>, system: &[PathBuf]) -> Option<&'static str> {
    // A disk or a top folder (/, C:\, /home, /Users).
    if normal_parts(p) < 2 {
        return Some("system");
    }
    if let Some(h) = home {
        if h.starts_with(p) {
            return Some("home");
        }
    }
    // /Volumes/USB/file is fine on a Mac; the volume itself is not.
    if p.starts_with("/Volumes") || p.starts_with("/media") || p.starts_with("/mnt") || p.starts_with("/run/media") {
        let depth = if p.starts_with("/run/media") { 4 } else if p.starts_with("/media") { 3 } else { 2 };
        return if normal_parts(p) <= depth { Some("system") } else { None };
    }
    // Inside the temporary folder (on a Mac it lives under /var/folders) is fine.
    let temp = std::env::temp_dir();
    let in_temp = p.starts_with(&temp) && normal_parts(p) > normal_parts(&temp);
    if !in_temp && system.iter().any(|s| p.starts_with(s)) {
        return Some("system");
    }
    if let Ok(exe) = std::env::current_exe() {
        if exe.starts_with(p) {
            return Some("system");
        }
    }
    None
}

/// Counts the files under a folder (links not followed), up to `limit`.
fn walk_count(dir: &Path, limit: u64) -> (u64, u64) {
    let (mut files, mut bytes) = (0u64, 0u64);
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() {
                stack.push(e.path());
            } else {
                files += 1;
                if ft.is_file() {
                    bytes += e.metadata().map(|m| m.len()).unwrap_or(0);
                }
                if files > limit {
                    return (files, bytes);
                }
            }
        }
    }
    (files, bytes)
}

fn absolute(p: &Path) -> PathBuf {
    // Not canonicalize(): a link must stay the link, not the file it points to.
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().map(|c| c.join(p)).unwrap_or_else(|_| p.to_path_buf())
    }
}

fn describe(path: &Path) -> Item {
    let p = absolute(path);
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.to_string_lossy().into_owned());
    let name = trash::original_name(&p).unwrap_or(name);
    let mut item = Item { path: p.to_string_lossy().into_owned(), name, dir: false, files: 0, size: 0.0, refused: String::new() };
    let Ok(meta) = fs::symlink_metadata(&p) else {
        item.refused = "missing".into();
        return item;
    };
    if let Some(why) = refusal(&p, home().as_deref(), &system_roots()) {
        item.refused = why.into();
        return item;
    }
    if meta.is_dir() {
        item.dir = true;
        let (files, bytes) = walk_count(&p, MAX_FILES);
        item.files = files;
        item.size = bytes as f64;
        if files > MAX_FILES {
            item.refused = "big".into();
        }
    } else {
        item.files = 1;
        item.size = if meta.is_file() { meta.len() as f64 } else { 0.0 };
    }
    item
}

#[tauri::command]
fn describe_paths(paths: Vec<String>) -> Vec<Item> {
    let mut seen = std::collections::HashSet::new();
    paths.iter().take(500).filter(|p| seen.insert((*p).clone())).map(|p| describe(Path::new(p))).collect()
}

#[tauri::command]
async fn pick(app: AppHandle, folder: bool) -> Vec<Item> {
    let picked: Vec<PathBuf> = if folder {
        app.dialog().file().blocking_pick_folders().unwrap_or_default().into_iter().filter_map(|f| f.into_path().ok()).collect()
    } else {
        app.dialog().file().blocking_pick_files().unwrap_or_default().into_iter().filter_map(|f| f.into_path().ok()).collect()
    };
    picked.iter().map(|p| describe(p)).collect()
}

fn random_name(dir: &Path) -> PathBuf {
    let mut b = [0u8; 12];
    let _ = getrandom::fill(&mut b);
    let name: String = b.iter().map(|x| format!("{x:02x}")).collect();
    dir.join(name)
}

/// Overwrites, empties, renames and deletes one regular file.
fn shred_file(path: &Path, stop: &AtomicBool, mut progress: impl FnMut(u64)) -> std::io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() {
        // A link or something special: remove the entry itself only.
        return fs::remove_file(path);
    }
    let mut perms = meta.permissions();
    if perms.readonly() {
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        fs::set_permissions(path, perms)?;
    }
    let len = meta.len();
    {
        let mut f = OpenOptions::new().write(true).open(path)?;
        f.seek(SeekFrom::Start(0))?;
        let mut buf = vec![0u8; BLOCK];
        let mut left = len;
        while left > 0 {
            if stop.load(Ordering::Relaxed) {
                return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "stopped"));
            }
            let n = left.min(BLOCK as u64) as usize;
            getrandom::fill(&mut buf[..n]).map_err(|e| std::io::Error::other(e.to_string()))?;
            f.write_all(&buf[..n])?;
            left -= n as u64;
            progress(n as u64);
        }
        f.sync_all()?;
        f.set_len(0)?;
        f.sync_all()?;
    }
    let target = path.parent().map(random_name).unwrap_or_else(|| path.to_path_buf());
    let last = if fs::rename(path, &target).is_ok() { target } else { path.to_path_buf() };
    fs::remove_file(last)
}

#[derive(Clone, serde::Serialize)]
struct Progress {
    done: f64,
    total: f64,
    files: u64,
    name: String,
}

#[derive(serde::Serialize, Default, Debug)]
struct Report {
    files: u64,
    failed: Vec<String>,
    stopped: bool,
}

/// Deletes one chosen item and, when it was in the Trash and is gone, the Trash's record of it.
fn shred_item(p: &Path, stop: &AtomicBool, report: &mut Report, tick: &mut dyn FnMut(u64, &Path, bool)) {
    let record = trash::record(p);
    shred_one(p, stop, report, tick);
    if let Some(r) = record {
        if fs::symlink_metadata(p).is_err() {
            let _ = fs::remove_file(r);
        }
    }
}

/// The items in the Trash, described like chosen files (for the list; nothing is deleted).
#[tauri::command]
async fn trash_items() -> Result<Vec<Item>, String> {
    tauri::async_runtime::spawn_blocking(|| trash::items().map(|v| v.iter().take(500).map(|p| describe(p)).collect()))
        .await
        .map_err(|e| e.to_string())?
}

/// Deletes one chosen item (file, link or folder) and everything in it.
fn shred_one(p: &Path, stop: &AtomicBool, report: &mut Report, tick: &mut dyn FnMut(u64, &Path, bool)) {
    let Ok(meta) = fs::symlink_metadata(p) else { return };
    if !meta.is_dir() {
        match shred_file(p, stop, |n| tick(n, p, false)) {
            Ok(()) => {
                report.files += 1;
                tick(0, p, true);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => report.stopped = true,
            Err(_) => report.failed.push(p.to_string_lossy().into_owned()),
        }
        return;
    }
    // Files first (depth first), then the folders from the deepest up.
    let mut dirs = vec![p.to_path_buf()];
    let mut stack = vec![p.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else {
            report.failed.push(d.to_string_lossy().into_owned());
            continue;
        };
        for e in rd.flatten() {
            if stop.load(Ordering::Relaxed) {
                report.stopped = true;
                return;
            }
            let path = e.path();
            match e.file_type() {
                Ok(ft) if ft.is_dir() => {
                    dirs.push(path.clone());
                    stack.push(path);
                }
                _ => match shred_file(&path, stop, |n| tick(n, &path, false)) {
                    Ok(()) => {
                        report.files += 1;
                        tick(0, &path, true);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {
                        report.stopped = true;
                        return;
                    }
                    Err(_) => report.failed.push(path.to_string_lossy().into_owned()),
                },
            }
        }
    }
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    for d in dirs {
        let _ = fs::remove_dir(&d);
    }
}

#[derive(Default)]
struct Job(std::sync::Mutex<Option<Arc<AtomicBool>>>);

/// Deletes the ticked items, again checking each one first. Emits "progress".
#[tauri::command]
async fn shred(app: AppHandle, paths: Vec<String>, job: tauri::State<'_, Job>) -> Result<Report, String> {
    let items: Vec<Item> = paths.iter().take(500).map(|p| describe(Path::new(p))).collect();
    if let Some(bad) = items.iter().find(|i| !i.refused.is_empty() && i.refused != "missing") {
        return Err(format!("refused: {}", bad.path));
    }
    let stop = Arc::new(AtomicBool::new(false));
    *job.0.lock().map_err(|_| "busy")? = Some(stop.clone());
    let total: f64 = items.iter().map(|i| i.size).sum();
    tauri::async_runtime::spawn_blocking(move || {
        let mut report = Report::default();
        let mut done = 0u64;
        let mut files = 0u64;
        let mut last = Instant::now();
        let mut tick = |n: u64, p: &Path, finished: bool| {
            done += n;
            if finished {
                files += 1;
            }
            if last.elapsed() >= Duration::from_millis(120) || finished && files % 50 == 0 {
                last = Instant::now();
                let name = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                let _ = app.emit("progress", Progress { done: done as f64, total, files, name });
            }
        };
        for it in items.iter().filter(|i| i.refused.is_empty()) {
            if stop.load(Ordering::Relaxed) {
                report.stopped = true;
                break;
            }
            shred_item(Path::new(&it.path), &stop, &mut report, &mut tick);
            if report.stopped {
                break;
            }
        }
        report
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn stop(job: tauri::State<'_, Job>) {
    if let Ok(slot) = job.0.lock() {
        if let Some(s) = slot.as_ref() {
            s.store(true, Ordering::Relaxed);
        }
    }
}

/// The kind of disk the chosen items are on (the worst of them), for the warning in the window.
#[tauri::command]
async fn disk_kind(paths: Vec<String>) -> disk::Kind {
    tauri::async_runtime::spawn_blocking(move || disk::worst(paths.iter().take(200).map(|p| disk::kind_of(Path::new(p)))))
        .await
        .unwrap_or(disk::Kind::Unknown)
}

mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Job::default())
        .setup(|app| {
            window::setup(app.handle(), settings::settings_path());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window::win_ready,
            window::win_zoom,
            window::win_theme,
            window::report_problem,
            describe_paths,
            pick,
            trash_items,
            shred,
            stop,
            disk_kind,
            settings::load_settings,
            settings::save_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Secure delete");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("soffitta-shred-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn refuses_disks_home_and_system() {
        let sys = system_roots();
        let home = PathBuf::from(if cfg!(windows) { "C:\\Users\\maria" } else { "/home/maria" });
        let root = PathBuf::from(if cfg!(windows) { "C:\\" } else { "/" });
        assert_eq!(refusal(&root, Some(&home), &sys), Some("system"));
        assert_eq!(refusal(&home, Some(&home), &sys), Some("home"));
        assert_eq!(refusal(home.parent().unwrap(), Some(&home), &sys), Some("system"));
        assert_eq!(refusal(&home.join("Documents").join("old.pdf"), Some(&home), &sys), None);
        if !cfg!(windows) {
            assert_eq!(refusal(Path::new("/usr/bin/ls"), Some(&home), &sys), Some("system"));
            assert_eq!(refusal(Path::new("/Volumes/USB"), Some(&home), &sys), Some("system"));
            assert_eq!(refusal(Path::new("/Volumes/USB/secret.txt"), Some(&home), &sys), None);
            assert_eq!(refusal(Path::new("/media/maria/USB"), Some(&home), &sys), Some("system"));
            assert_eq!(refusal(Path::new("/media/maria/USB/a.txt"), Some(&home), &sys), None);
        }
    }

    #[test]
    fn file_is_overwritten_then_gone() {
        let d = tmp("file");
        let f = d.join("secret.txt");
        fs::write(&f, b"my secret text ".repeat(100_000)).unwrap();
        // Keep a second handle to see the bytes after the overwrite (Unix only).
        #[cfg(unix)]
        let mut keep = fs::File::open(&f).unwrap();
        let mut seen = 0;
        shred_file(&f, &AtomicBool::new(false), |n| seen += n).unwrap();
        assert_eq!(seen, 1_500_000);
        assert!(!f.exists());
        assert_eq!(fs::read_dir(&d).unwrap().count(), 0, "no renamed leftovers");
        #[cfg(unix)]
        {
            let mut rest = Vec::new();
            keep.read_to_end(&mut rest).unwrap();
            assert!(rest.is_empty(), "emptied");
        }
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn folder_with_link_keeps_the_target() {
        let d = tmp("dir");
        let outside = d.join("outside.txt");
        fs::write(&outside, b"keep me").unwrap();
        let victim = d.join("victim");
        fs::create_dir_all(victim.join("sub/deeper")).unwrap();
        fs::write(victim.join("a.txt"), b"a").unwrap();
        fs::write(victim.join("sub/deeper/b.bin"), vec![7u8; 3 * BLOCK + 5]).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, victim.join("link")).unwrap();
        let mut report = Report::default();
        shred_item(&victim, &AtomicBool::new(false), &mut report, &mut |_, _, _| {});
        assert!(!victim.exists(), "{report:?}");
        assert!(report.failed.is_empty());
        assert_eq!(fs::read(&outside).unwrap(), b"keep me");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn stop_leaves_the_rest() {
        let d = tmp("stop");
        let f = d.join("big.bin");
        fs::write(&f, vec![1u8; 2 * BLOCK]).unwrap();
        let stop = AtomicBool::new(true);
        let err = shred_file(&f, &stop, |_| {}).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::Interrupted);
        assert!(f.exists());
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_trash_is_listed_and_its_records_go_too() {
        let d = tmp("trash");
        std::fs::create_dir_all(d.join("Trash/files")).unwrap();
        std::fs::create_dir_all(d.join("Trash/info")).unwrap();
        std::fs::write(d.join("Trash/files/old.txt"), b"secret").unwrap();
        std::fs::write(d.join("Trash/info/old.txt.trashinfo"), b"[Trash Info]\n").unwrap();
        std::env::set_var("XDG_DATA_HOME", &d);
        let items = trash::items().unwrap();
        assert_eq!(items, vec![d.join("Trash/files/old.txt")]);
        let mut report = Report::default();
        shred_item(&items[0], &AtomicBool::new(false), &mut report, &mut |_, _, _| {});
        assert_eq!(report.files, 1);
        assert!(!d.join("Trash/files/old.txt").exists());
        assert!(!d.join("Trash/info/old.txt.trashinfo").exists());
        assert!(trash::items().unwrap().is_empty());
        std::env::remove_var("XDG_DATA_HOME");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn describes() {
        let d = tmp("describe");
        fs::write(d.join("x.txt"), b"12345").unwrap();
        let it = describe(&d);
        assert!(it.dir && it.files == 1 && it.size == 5.0 && it.refused.is_empty(), "{it:?}");
        assert_eq!(describe(&d.join("nope")).refused, "missing");
        fs::remove_dir_all(&d).unwrap();
    }
}
