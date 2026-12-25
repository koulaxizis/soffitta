//! Soffitta Simple backup: copies folders to a USB stick or a second disk.
//!
//! Two ways: "copy" keeps a browsable copy and only copies new or changed files;
//! "zip" makes a dated .zip each time and keeps the newest N.
//! Never deletes or changes anything in the source folders. In the destination it only writes
//! inside "Soffitta Backup", and only deletes its own old .zip files.

use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

const ROOT_NAME: &str = "Soffitta Backup";
const MAX_SOURCES: usize = 20;
const MAX_KEEP: u32 = 100;

#[derive(Clone, Debug, Deserialize)]
struct Job {
    sources: Vec<PathBuf>,
    dest: PathBuf,
    /// "copy" or "zip".
    mode: String,
    /// Zips to keep per source (zip mode).
    keep: u32,
    /// Local time from the window, e.g. 2026-12-19_1830, used in zip names.
    stamp: String,
    /// Leave out caches and temporary files (see `is_temp`).
    #[serde(default, rename = "skipTemp")]
    skip_temp: bool,
}

#[derive(Clone, Serialize, Default)]
struct Progress {
    files: u64,
    bytes: u64,
    current: String,
}

#[derive(Serialize, Default, Debug)]
struct Report {
    copied: u64,
    unchanged: u64,
    bytes: u64,
    failed: u64,
    removed_zips: u64,
    /// Files read back from the backup after writing and found the same.
    checked: u64,
    /// Files whose copy did not read back the same (the line in the window then says so).
    bad: u64,
}

#[derive(Default)]
struct Busy(AtomicBool);

fn valid_stamp(s: &str) -> bool {
    s.len() == 15 && s.chars().enumerate().all(|(i, c)| match i {
        4 | 7 => c == '-',
        10 => c == '_',
        _ => c.is_ascii_digit(),
    })
}

/// A zip's stamp: the minute it was made, plus "-2" … "-9" when more than one was made in
/// that minute (so a second zip never replaces the first).
fn zip_stamp_ok(s: &str) -> bool {
    let b = s.as_bytes();
    match b.len() {
        15 => valid_stamp(s),
        17 => b[15] == b'-' && (b'2'..=b'9').contains(&b[16]) && valid_stamp(&s[..15]),
        _ => false,
    }
}

/// The first zip name for this minute that is not taken yet.
fn free_zip(root: &Path, name: &str, stamp: &str) -> PathBuf {
    let first = root.join(zip_name(name, stamp));
    if !first.exists() {
        return first;
    }
    (2..=9).map(|n| root.join(zip_name(name, &format!("{stamp}-{n}")))).find(|p| !p.exists()).unwrap_or(first)
}

/// A short, safe folder name for a source ("Documents", "Photos-2" …).
fn safe_name(p: &Path) -> String {
    let raw = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Disk".into());
    let clean: String = raw
        .chars()
        .map(|c| if c.is_control() || "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    let clean = clean.trim().trim_matches('.').to_string();
    if clean.is_empty() { "Folder".into() } else { clean }
}

/// Unique names for the sources, in order.
fn names(sources: &[PathBuf]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in sources {
        let base = safe_name(s);
        let mut name = base.clone();
        let mut n = 2;
        while out.iter().any(|o| o.eq_ignore_ascii_case(&name)) {
            name = format!("{base}-{n}");
            n += 1;
        }
        out.push(name);
    }
    out
}

fn canon(p: &Path) -> Result<PathBuf, String> {
    fs::canonicalize(p).map_err(|e| format!("{}: {e}", p.display()))
}

/// Sources and destination must exist, and neither may be inside the other.
fn check(job: &Job) -> Result<(Vec<PathBuf>, PathBuf), String> {
    if job.sources.is_empty() || job.sources.len() > MAX_SOURCES {
        return Err("sources".into());
    }
    if job.mode != "copy" && job.mode != "zip" {
        return Err("mode".into());
    }
    if !valid_stamp(&job.stamp) {
        return Err("stamp".into());
    }
    let dest = canon(&job.dest)?;
    if !dest.is_dir() {
        return Err("destination is not a folder".into());
    }
    let mut srcs = Vec::new();
    for s in &job.sources {
        let c = canon(s)?;
        if !c.is_dir() {
            return Err(format!("{} is not a folder", s.display()));
        }
        if dest.starts_with(&c) || c.starts_with(&dest) {
            return Err("overlap".into());
        }
        srcs.push(c);
    }
    Ok((srcs, dest))
}

/// Folders and files that are only caches or half-written temporary files: left out when the
/// window asks to skip them. Checked by name only; nothing is opened.
fn is_temp(name: &str, is_dir: bool) -> bool {
    const DIRS: [&str; 8] = ["node_modules", "__pycache__", ".cache", "Cache", "cache", "$RECYCLE.BIN", ".Trash", ".Trashes"];
    const FILES: [&str; 3] = ["Thumbs.db", ".DS_Store", "desktop.ini"];
    const EXTS: [&str; 6] = [".tmp", ".temp", ".part", ".crdownload", ".partial", ".soffitta-part"];
    if is_dir {
        return DIRS.contains(&name);
    }
    let lower = name.to_ascii_lowercase();
    FILES.contains(&name) || name.starts_with("~$") || EXTS.iter().any(|e| lower.ends_with(e))
}

/// True when two files hold the same bytes (read in parts, so big files need little memory).
fn same_content(a: &Path, b: &Path) -> bool {
    let (Ok(mut fa), Ok(mut fb)) = (File::open(a), File::open(b)) else { return false };
    let (mut ba, mut bb) = (vec![0u8; 256 * 1024], vec![0u8; 256 * 1024]);
    loop {
        let Ok(na) = read_full(&mut fa, &mut ba) else { return false };
        let Ok(nb) = read_full(&mut fb, &mut bb) else { return false };
        if na != nb || ba[..na] != bb[..nb] {
            return false;
        }
        if na == 0 {
            return true;
        }
    }
}

fn read_full(f: &mut File, buf: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        let k = f.read(&mut buf[n..])?;
        if k == 0 {
            break;
        }
        n += k;
    }
    Ok(n)
}

/// Reads every entry of a finished zip to its end (which checks each entry's CRC) and returns
/// how many entries it holds.
fn verify_zip(path: &Path) -> io::Result<u64> {
    let mut zip = zip::ZipArchive::new(File::open(path)?).map_err(io::Error::other)?;
    for i in 0..zip.len() {
        let mut e = zip.by_index(i).map_err(io::Error::other)?;
        io::copy(&mut e, &mut io::sink())?;
    }
    Ok(zip.len() as u64)
}

/// All regular files under `dir` (no symlinks), as (absolute, relative) paths.
fn files_under(dir: &Path, skip_temp: bool) -> Vec<(PathBuf, PathBuf)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(m) = fs::symlink_metadata(&p) else { continue };
            if m.file_type().is_symlink() {
                continue;
            }
            if skip_temp && is_temp(&e.file_name().to_string_lossy(), m.is_dir()) {
                continue;
            }
            if m.is_dir() {
                stack.push(p);
            } else if m.is_file() {
                if let Ok(rel) = p.strip_prefix(dir) {
                    out.push((p.clone(), rel.to_path_buf()));
                }
            }
        }
    }
    out.sort_by(|a, b| a.1.cmp(&b.1));
    out
}

fn needs_copy(src: &fs::Metadata, dst: &Path) -> bool {
    match fs::metadata(dst) {
        Ok(d) => {
            if d.len() != src.len() {
                return true;
            }
            match (src.modified(), d.modified()) {
                // 2 s slack for FAT/exFAT USB sticks.
                (Ok(s), Ok(t)) => s.duration_since(t).map(|x| x.as_secs() > 2).unwrap_or(false),
                _ => true,
            }
        }
        Err(_) => true,
    }
}

/// Copies through a temporary name, then renames, so a pulled-out stick never leaves half a file
/// under the real name. Keeps the modified time.
fn copy_file(src: &Path, dst: &Path) -> io::Result<u64> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = dst.with_extension("soffitta-part");
    let n = fs::copy(src, &tmp)?;
    if let Ok(t) = fs::metadata(src).and_then(|m| m.modified()) {
        if let Ok(f) = File::options().write(true).open(&tmp) {
            let _ = f.set_modified(t);
        }
    }
    fs::rename(&tmp, dst)?;
    Ok(n)
}

fn emit(app: Option<&AppHandle>, p: &Progress, last: &mut Instant) {
    if let Some(app) = app {
        if last.elapsed().as_millis() >= 150 {
            let _ = app.emit("backup", p.clone());
            *last = Instant::now();
        }
    }
}

fn run_copy(srcs: &[PathBuf], names: &[String], root: &Path, skip_temp: bool, app: Option<&AppHandle>) -> Report {
    let mut r = Report::default();
    let mut p = Progress::default();
    let mut last = Instant::now();
    for (src, name) in srcs.iter().zip(names) {
        let target = root.join(name);
        for (abs, rel) in files_under(src, skip_temp) {
            let Ok(m) = fs::metadata(&abs) else {
                r.failed += 1;
                continue;
            };
            let dst = target.join(&rel);
            p.current = rel.to_string_lossy().into_owned();
            if needs_copy(&m, &dst) {
                match copy_file(&abs, &dst) {
                    Ok(n) => {
                        r.copied += 1;
                        r.bytes += n;
                        p.bytes += n;
                        if same_content(&abs, &dst) {
                            r.checked += 1;
                        } else {
                            r.bad += 1;
                        }
                    }
                    Err(_) => r.failed += 1,
                }
            } else {
                r.unchanged += 1;
            }
            p.files += 1;
            emit(app, &p, &mut last);
        }
    }
    r
}

fn zip_name(name: &str, stamp: &str) -> String {
    format!("{name} {stamp}.zip")
}

/// This source's zips in `root`, oldest first (the stamp sorts by time).
fn own_zips(root: &Path, name: &str) -> Vec<PathBuf> {
    let prefix = format!("{name} ");
    let mut v: Vec<PathBuf> = fs::read_dir(root)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    let f = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    f.strip_prefix(&prefix)
                        .and_then(|rest| rest.strip_suffix(".zip"))
                        .is_some_and(zip_stamp_ok)
                        && p.is_file()
                })
                .collect()
        })
        .unwrap_or_default();
    // By stamp, a minute's first zip before its "-2": plain name order would put "-2" first.
    v.sort_by_key(|p| {
        let f = p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if f.len() >= 2 && f.as_bytes()[f.len() - 2] == b'-' { f } else { f + "-1" }
    });
    v
}

fn write_zip(src: &Path, out: &Path, skip_temp: bool, p: &mut Progress, r: &mut Report, app: Option<&AppHandle>, last: &mut Instant) -> io::Result<()> {
    let tmp = out.with_extension("soffitta-part");
    let mut zip = zip::ZipWriter::new(File::create(&tmp)?);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .large_file(true);
    let mut buf = vec![0u8; 256 * 1024];
    for (abs, rel) in files_under(src, skip_temp) {
        let name = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/");
        let Ok(mut f) = File::open(&abs) else {
            r.failed += 1;
            continue;
        };
        zip.start_file(name.clone(), opts).map_err(io::Error::other)?;
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            zip.write_all(&buf[..n])?;
            p.bytes += n as u64;
            r.bytes += n as u64;
        }
        r.copied += 1;
        p.files += 1;
        p.current = name;
        emit(app, p, last);
    }
    zip.finish().map_err(io::Error::other)?;
    fs::rename(&tmp, out)
}

fn run_zip(srcs: &[PathBuf], names: &[String], root: &Path, stamp: &str, keep: u32, skip_temp: bool, app: Option<&AppHandle>) -> Report {
    let mut r = Report::default();
    let mut p = Progress::default();
    let mut last = Instant::now();
    let keep = keep.clamp(1, MAX_KEEP) as usize;
    for (src, name) in srcs.iter().zip(names) {
        let out = free_zip(root, name, stamp);
        let before = r.copied;
        if write_zip(src, &out, skip_temp, &mut p, &mut r, app, &mut last).is_err() {
            r.failed += 1;
            let _ = fs::remove_file(out.with_extension("soffitta-part"));
            continue;
        }
        // Read the new zip back: every entry must be there and whole before old zips go.
        match verify_zip(&out) {
            Ok(n) if n == r.copied - before => r.checked += n,
            _ => {
                r.bad += (r.copied - before).max(1);
                continue;
            }
        }
        let zips = own_zips(root, name);
        if zips.len() > keep {
            for old in &zips[..zips.len() - keep] {
                if fs::remove_file(old).is_ok() {
                    r.removed_zips += 1;
                }
            }
        }
    }
    r
}

fn do_backup(job: &Job, app: Option<&AppHandle>) -> Result<Report, String> {
    let (srcs, dest) = check(job)?;
    let root = dest.join(ROOT_NAME);
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let names = names(&srcs);
    Ok(if job.mode == "zip" {
        run_zip(&srcs, &names, &root, &job.stamp, job.keep, job.skip_temp, app)
    } else {
        run_copy(&srcs, &names, &root, job.skip_temp, app)
    })
}

#[tauri::command]
async fn backup(job: Job, app: AppHandle) -> Result<Report, String> {
    let busy = app.state::<Busy>();
    if busy.0.swap(true, Ordering::SeqCst) {
        return Err("busy".into());
    }
    let app2 = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || do_backup(&job, Some(&app2)))
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r);
    busy.0.store(false, Ordering::SeqCst);
    res
}

#[derive(Serialize)]
struct Snapshot {
    file: String,
    name: String,
    stamp: String,
    bytes: u64,
}

/// The zips in the destination's backup folder, newest first.
#[tauri::command]
fn list_zips(dest: PathBuf) -> Vec<Snapshot> {
    let root = dest.join(ROOT_NAME);
    let mut v: Vec<Snapshot> = fs::read_dir(&root)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let f = e.file_name().to_string_lossy().into_owned();
                    let base = f.strip_suffix(".zip")?;
                    let (name, stamp) = base.rsplit_once(' ')?;
                    if !zip_stamp_ok(stamp) {
                        return None;
                    }
                    let bytes = e.metadata().ok()?.len();
                    Some(Snapshot { file: f.clone(), name: name.into(), stamp: stamp.into(), bytes })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| b.stamp.cmp(&a.stamp).then(a.name.cmp(&b.name)));
    v
}

/// Unpacks one of our zips into a new folder next to it ("… restored N"); never overwrites.
fn do_restore(dest: &Path, file: &str) -> Result<PathBuf, String> {
    if file.contains(['/', '\\']) || !file.ends_with(".zip") {
        return Err("name".into());
    }
    let root = canon(&dest.join(ROOT_NAME))?;
    let zip_path = root.join(file);
    let base = file.trim_end_matches(".zip");
    let mut out = root.join(format!("{base} restored"));
    let mut n = 2;
    while out.exists() {
        out = root.join(format!("{base} restored {n}"));
        n += 1;
    }
    let mut archive = zip::ZipArchive::new(File::open(&zip_path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        // enclosed_name() refuses "../" and absolute paths.
        let Some(rel) = entry.enclosed_name() else { continue };
        let target = out.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut f = File::create_new(&target).map_err(|e| e.to_string())?;
        io::copy(&mut entry, &mut f).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    Ok(out)
}

#[tauri::command]
async fn restore(dest: PathBuf, file: String, app: AppHandle) -> Result<String, String> {
    let out = tauri::async_runtime::spawn_blocking(move || do_restore(&dest, &file))
        .await
        .map_err(|e| e.to_string())??;
    let _ = app.opener().open_path(out.to_string_lossy(), None::<&str>);
    Ok(out.to_string_lossy().into_owned())
}

#[tauri::command]
async fn pick_folder(app: AppHandle) -> Option<String> {
    let picked = app.dialog().file().blocking_pick_folder()?;
    picked.as_path().map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn open_backup_folder(dest: PathBuf, app: AppHandle) -> Result<(), String> {
    let root = dest.join(ROOT_NAME);
    let target = if root.is_dir() { root } else { dest };
    app.opener().open_path(target.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

/// Is the destination there (the USB stick or disk is plugged in)? Read-only.
#[tauri::command]
fn dest_present(dest: PathBuf) -> bool {
    dest.is_dir()
}

/// The disk was plugged in: ask for attention without stealing focus.
#[tauri::command]
fn notice(app: AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }
}

/// Portable: settings live in a small JSON file next to the app.
const SETTINGS_FILE: &str = "soffitta-backup.json";
const SETTINGS_MAX: usize = 32 * 1024;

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

/// Folders dropped on the window (files are left out).
#[tauri::command]
fn dropped_folders(paths: Vec<String>) -> Vec<String> {
    paths.into_iter().filter(|p| std::path::Path::new(p).is_dir()).take(20).collect()
}

mod chain;
mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Busy::default())
        .setup(|app| {
            window::setup(app.handle(), settings_path());
            chain::setup(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window::win_ready,
            window::win_zoom,
            window::win_theme,
            window::report_problem,
            dropped_folders,
            backup,
            list_zips,
            restore,
            pick_folder,
            open_backup_folder,
            dest_present,
            notice,
            load_settings,
            save_settings,
            chain::chain_step,
            chain::chain_done
        ])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Simple backup");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("soffitta-backup-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn job(src: &Path, dest: &Path, mode: &str, stamp: &str, keep: u32) -> Job {
        Job { sources: vec![src.into()], dest: dest.into(), mode: mode.into(), keep, stamp: stamp.into(), skip_temp: false }
    }

    #[test]
    fn temporary_files_are_left_out_only_when_asked_and_copies_are_checked() {
        for mode in ["copy", "zip"] {
            let src = tmp(&format!("tsrc-{mode}"));
            let dest = tmp(&format!("tdest-{mode}"));
            fs::create_dir_all(src.join("node_modules/x")).unwrap();
            fs::create_dir_all(src.join("work")).unwrap();
            fs::write(src.join("node_modules/x/i.js"), b"lib").unwrap();
            fs::write(src.join("work/report.docx"), b"real").unwrap();
            fs::write(src.join("work/~$report.docx"), b"lock").unwrap();
            fs::write(src.join("work/film.mp4.crdownload"), b"half").unwrap();
            let mut j = job(&src, &dest, mode, "2026-12-21_1830", 5);
            j.skip_temp = true;
            let r = do_backup(&j, None).unwrap();
            assert_eq!((r.copied, r.checked, r.bad, r.failed), (1, 1, 0, 0), "{mode}");
            let mut j = job(&src, &dest, mode, "2026-12-21_1831", 5);
            j.skip_temp = false;
            let r = do_backup(&j, None).unwrap();
            assert_eq!(r.bad, 0, "{mode}");
            assert_eq!(r.checked, if mode == "zip" { 4 } else { 3 }, "{mode}");
            fs::remove_dir_all(&src).unwrap();
            fs::remove_dir_all(&dest).unwrap();
        }
    }

    #[test]
    fn the_window_sends_skip_temp() {
        let j: Job = serde_json::from_str(r#"{"sources":[],"dest":"/x","mode":"copy","keep":5,"stamp":"2026-12-21_1830","skipTemp":true}"#).unwrap();
        assert!(j.skip_temp);
        let j: Job = serde_json::from_str(r#"{"sources":[],"dest":"/x","mode":"copy","keep":5,"stamp":"2026-12-21_1830"}"#).unwrap();
        assert!(!j.skip_temp);
    }

    #[test]
    fn temp_names() {
        assert!(is_temp("node_modules", true));
        assert!(!is_temp("node_modules", false));
        assert!(is_temp("~$Βιβλίο.xlsx", false));
        assert!(is_temp("a.TMP", false));
        assert!(!is_temp("Temp notes.txt", false));
        assert!(!is_temp("Documents", true));
    }

    #[test]
    fn stamps_and_names() {
        assert!(valid_stamp("2026-12-19_1830"));
        assert!(!valid_stamp("2026-12-19 1830"));
        assert!(!valid_stamp("../../etc/x"));
        assert_eq!(names(&["/a/Docs".into(), "/b/docs".into(), "/c/Docs".into()]), vec!["Docs", "docs-2", "Docs-3"]);
        assert_eq!(safe_name(Path::new("/x/a:b?")), "a_b_");
    }

    #[test]
    fn copy_mode_copies_only_changes_and_never_touches_the_source() {
        let src = tmp("src");
        let dest = tmp("dest");
        fs::create_dir_all(src.join("sub")).unwrap();
        fs::write(src.join("a.txt"), b"one").unwrap();
        fs::write(src.join("sub/b.txt"), b"two").unwrap();
        let r = do_backup(&job(&src, &dest, "copy", "2026-12-19_1830", 5), None).unwrap();
        assert_eq!((r.copied, r.unchanged, r.failed), (2, 0, 0));
        let name = safe_name(&src);
        assert_eq!(fs::read(dest.join(ROOT_NAME).join(&name).join("sub/b.txt")).unwrap(), b"two");
        let r = do_backup(&job(&src, &dest, "copy", "2026-12-19_1831", 5), None).unwrap();
        assert_eq!((r.copied, r.unchanged), (0, 2));
        fs::write(src.join("a.txt"), b"changed!").unwrap();
        let r = do_backup(&job(&src, &dest, "copy", "2026-12-19_1832", 5), None).unwrap();
        assert_eq!((r.copied, r.unchanged), (1, 1));
        assert_eq!(fs::read(src.join("sub/b.txt")).unwrap(), b"two");
        fs::remove_dir_all(&src).unwrap();
        fs::remove_dir_all(&dest).unwrap();
    }

    #[test]
    fn two_zips_in_one_minute_both_stay() {
        let t = std::env::temp_dir().join(format!("soffitta-backup-minute-{}", std::process::id()));
        let _ = fs::remove_dir_all(&t);
        fs::create_dir_all(&t).unwrap();
        let a = free_zip(&t, "Docs", "2026-12-22_1830");
        fs::write(&a, b"x").unwrap();
        let b = free_zip(&t, "Docs", "2026-12-22_1830");
        assert_ne!(a, b);
        fs::write(&b, b"y").unwrap();
        assert_eq!(own_zips(&t, "Docs"), vec![a, b]);
        assert!(zip_stamp_ok("2026-12-22_1830-2") && !zip_stamp_ok("2026-12-22_1830-1") && !zip_stamp_ok("2026-12-22_1830-x"));
        fs::remove_dir_all(&t).unwrap();
    }

    #[test]
    fn zip_mode_keeps_newest_n_and_restores_to_a_new_folder() {
        let src = tmp("zsrc");
        let dest = tmp("zdest");
        fs::create_dir_all(src.join("deep/er")).unwrap();
        fs::write(src.join("deep/er/c.txt"), b"three").unwrap();
        for m in 0..4 {
            do_backup(&job(&src, &dest, "zip", &format!("2026-12-19_183{m}"), 2), None).unwrap();
        }
        let list = list_zips(dest.clone());
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].stamp, "2026-12-19_1833");
        let out = do_restore(&dest, &list[0].file).unwrap();
        assert_eq!(fs::read(out.join("deep/er/c.txt")).unwrap(), b"three");
        let out2 = do_restore(&dest, &list[0].file).unwrap();
        assert_ne!(out, out2, "a second restore never overwrites the first");
        assert!(do_restore(&dest, "../x.zip").is_err());
        fs::remove_dir_all(&src).unwrap();
        fs::remove_dir_all(&dest).unwrap();
    }

    #[test]
    fn destination_inside_source_is_refused() {
        let src = tmp("ov");
        fs::create_dir_all(src.join("inner")).unwrap();
        assert!(do_backup(&job(&src, &src.join("inner"), "copy", "2026-12-19_1830", 5), None).is_err());
        assert!(do_backup(&job(&src.join("inner"), &src, "copy", "2026-12-19_1830", 5), None).is_err());
        fs::remove_dir_all(&src).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_not_followed() {
        let src = tmp("lsrc");
        let outside = tmp("lout");
        let dest = tmp("ldest");
        fs::write(outside.join("secret.txt"), b"x").unwrap();
        std::os::unix::fs::symlink(&outside, src.join("link")).unwrap();
        let r = do_backup(&job(&src, &dest, "copy", "2026-12-19_1830", 5), None).unwrap();
        assert_eq!(r.copied, 0);
        for d in [src, outside, dest] {
            fs::remove_dir_all(d).unwrap();
        }
    }
}
