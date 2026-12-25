//! Soffitta Junk cleaner.
//!
//! Safety rules (shared with orOS, Claude/Κοινό/shared/soffitta-oros/native-clean.md):
//! - The UI sends only category ids. Every folder is built here from the OS's known folders.
//! - Scan first. Cleaning deletes only files that the last scan listed and that still match the
//!   rules (regular file, old enough), never anything else.
//! - Never follow symlinks or junctions, never leave the category's folder or its disk.
//! - Browser caches only while that browser is closed.

use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

const HOUR: u64 = 3600;
const DAY: u64 = 24 * HOUR;
/// Deepest folder level a scan goes into.
const MAX_DEPTH: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Cat {
    Temp,
    Thumbs,
    Trash,
    Crash,
    Logs,
    Shader,
    Browser,
}

const ALL: [Cat; 7] = [Cat::Temp, Cat::Thumbs, Cat::Trash, Cat::Crash, Cat::Logs, Cat::Shader, Cat::Browser];

impl Cat {
    fn parse(s: &str) -> Option<Cat> {
        ALL.into_iter().find(|c| c.id() == s)
    }
    fn id(self) -> &'static str {
        match self {
            Cat::Temp => "temp",
            Cat::Thumbs => "thumbs",
            Cat::Trash => "trash",
            Cat::Crash => "crash",
            Cat::Logs => "logs",
            Cat::Shader => "shader",
            Cat::Browser => "browser",
        }
    }
}

/// One folder of a category.
struct Root {
    dir: PathBuf,
    /// Only files whose name passes this test (all files if None).
    only: Option<fn(&str) -> bool>,
    /// Go into subfolders.
    recursive: bool,
    /// Only files not modified for this long.
    min_age: Duration,
    /// Subfolder names (directly under `dir`) that are left alone.
    skip: &'static [&'static str],
    /// The browser this cache belongs to, if any.
    browser: Option<&'static str>,
}

impl Root {
    fn new(dir: PathBuf, min_age_secs: u64) -> Root {
        Root { dir, only: None, recursive: true, min_age: Duration::from_secs(min_age_secs), skip: &[], browser: None }
    }
}

fn env_dir(key: &str) -> Option<PathBuf> {
    std::env::var_os(key).filter(|v| !v.is_empty()).map(PathBuf::from)
}

#[cfg(not(windows))]
fn home() -> Option<PathBuf> {
    env_dir("HOME")
}

/// Expands a path whose parts may be "*" (any subfolder, no symlinks).
fn expand(base: &Path, parts: &[&str]) -> Vec<PathBuf> {
    let mut out = vec![base.to_path_buf()];
    for part in parts {
        let mut next = Vec::new();
        for p in &out {
            if *part == "*" {
                if let Ok(rd) = std::fs::read_dir(p) {
                    for e in rd.flatten() {
                        if let Ok(m) = std::fs::symlink_metadata(e.path()) {
                            if m.is_dir() && !is_link(&m) {
                                next.push(e.path());
                            }
                        }
                    }
                }
            } else {
                next.push(p.join(part));
            }
        }
        out = next;
    }
    out.retain(|p| std::fs::symlink_metadata(p).map(|m| m.is_dir() && !is_link(&m)).unwrap_or(false));
    out
}

fn browser_roots(list: &[(&'static str, PathBuf, &[&str])]) -> Vec<Root> {
    let mut roots = Vec::new();
    for (name, base, parts) in list {
        for dir in expand(base, parts) {
            let mut r = Root::new(dir, 0);
            r.browser = Some(name);
            roots.push(r);
        }
    }
    roots
}

#[cfg(windows)]
fn roots(cat: Cat) -> Vec<Root> {
    let Some(local) = env_dir("LOCALAPPDATA") else { return Vec::new() };
    let mut v = match cat {
        Cat::Temp => vec![Root::new(std::env::temp_dir(), DAY)],
        Cat::Thumbs => {
            let mut r = Root::new(local.join("Microsoft\\Windows\\Explorer"), 0);
            r.recursive = false;
            r.only = Some(|n| {
                let n = n.to_ascii_lowercase();
                (n.starts_with("thumbcache_") || n.starts_with("iconcache_")) && n.ends_with(".db")
            });
            vec![r]
        }
        Cat::Trash => Vec::new(), // handled by the Recycle Bin API
        Cat::Crash => vec![
            Root::new(local.join("CrashDumps"), 7 * DAY),
            Root::new(local.join("Microsoft\\Windows\\WER\\ReportArchive"), 7 * DAY),
        ],
        Cat::Logs => Vec::new(),
        Cat::Shader => vec![
            Root::new(local.join("D3DSCache"), 7 * DAY),
            Root::new(local.join("NVIDIA\\DXCache"), 7 * DAY),
            Root::new(local.join("AMD\\DxCache"), 7 * DAY),
        ],
        Cat::Browser => browser_roots(&[
            ("Edge", local.join("Microsoft\\Edge\\User Data"), &["*", "Cache", "Cache_Data"]),
            ("Edge", local.join("Microsoft\\Edge\\User Data"), &["*", "Code Cache"]),
            ("Chrome", local.join("Google\\Chrome\\User Data"), &["*", "Cache", "Cache_Data"]),
            ("Chrome", local.join("Google\\Chrome\\User Data"), &["*", "Code Cache"]),
            ("Firefox", local.join("Mozilla\\Firefox\\Profiles"), &["*", "cache2"]),
        ]),
    };
    v.retain(|r| r.dir.is_dir());
    v
}

#[cfg(target_os = "macos")]
fn roots(cat: Cat) -> Vec<Root> {
    let Some(home) = home() else { return Vec::new() };
    let caches = home.join("Library/Caches");
    let mut v = match cat {
        Cat::Temp => vec![Root::new(std::env::temp_dir(), DAY)],
        Cat::Thumbs => Vec::new(),
        Cat::Trash => vec![Root::new(home.join(".Trash"), 0)],
        Cat::Crash => vec![Root::new(home.join("Library/Logs/DiagnosticReports"), 7 * DAY)],
        Cat::Logs => {
            let mut r = Root::new(home.join("Library/Logs"), 30 * DAY);
            r.skip = &["DiagnosticReports"];
            vec![r]
        }
        Cat::Shader => Vec::new(),
        Cat::Browser => browser_roots(&[
            ("Chrome", caches.join("Google/Chrome"), &["*", "Cache"]),
            ("Edge", caches.join("Microsoft Edge"), &["*", "Cache"]),
            ("Firefox", caches.join("Firefox/Profiles"), &["*", "cache2"]),
        ]),
    };
    // ~/.Trash may be unreadable without Full Disk Access: keep it so the UI can say so.
    v.retain(|r| r.dir.is_dir() || cat == Cat::Trash);
    v
}

#[cfg(not(any(windows, target_os = "macos")))]
fn roots(cat: Cat) -> Vec<Root> {
    let Some(home) = home() else { return Vec::new() };
    let cache = env_dir("XDG_CACHE_HOME").unwrap_or_else(|| home.join(".cache"));
    let data = env_dir("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share"));
    let mut v = match cat {
        Cat::Temp => vec![Root::new(std::env::temp_dir(), DAY)],
        Cat::Thumbs => vec![Root::new(cache.join("thumbnails"), 0)],
        Cat::Trash => vec![Root::new(data.join("Trash/files"), 0), Root::new(data.join("Trash/info"), 0)],
        Cat::Crash | Cat::Logs => Vec::new(),
        Cat::Shader => vec![
            Root::new(cache.join("mesa_shader_cache"), 7 * DAY),
            Root::new(cache.join("nvidia/GLCache"), 7 * DAY),
        ],
        Cat::Browser => browser_roots(&[
            ("Firefox", cache.join("mozilla/firefox"), &["*", "cache2"]),
            ("Chrome", cache.join("google-chrome"), &["*", "Cache"]),
            ("Chromium", cache.join("chromium"), &["*", "Cache"]),
            ("Edge", cache.join("microsoft-edge"), &["*", "Cache"]),
        ]),
    };
    v.retain(|r| r.dir.is_dir());
    v
}

/// Whether a category exists on this OS at all.
fn offered(cat: Cat) -> bool {
    #[cfg(windows)]
    {
        !matches!(cat, Cat::Logs)
    }
    #[cfg(target_os = "macos")]
    {
        !matches!(cat, Cat::Thumbs | Cat::Shader)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        !matches!(cat, Cat::Crash | Cat::Logs)
    }
}

fn is_link(m: &std::fs::Metadata) -> bool {
    if m.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    false
}

#[cfg(unix)]
fn device(m: &std::fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    m.dev()
}
#[cfg(not(unix))]
fn device(_: &std::fs::Metadata) -> u64 {
    0
}

/// On Linux /tmp is shared by all users: only our own files.
#[cfg(all(unix, not(target_os = "macos")))]
fn owned_by_others(m: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    match std::fs::metadata("/proc/self") {
        Ok(me) => m.uid() != me.uid(),
        Err(_) => true,
    }
}
#[cfg(not(all(unix, not(target_os = "macos"))))]
fn owned_by_others(_: &std::fs::Metadata) -> bool {
    false
}

fn old_enough(m: &std::fs::Metadata, min_age: Duration, now: SystemTime) -> bool {
    if min_age.is_zero() {
        return true;
    }
    match m.modified() {
        Ok(t) => now.duration_since(t).map(|d| d >= min_age).unwrap_or(false),
        Err(_) => false,
    }
}

/// What a scan found in one category; kept until it is cleaned.
#[derive(Default)]
struct Plan {
    files: Vec<(PathBuf, u64, Duration)>,
    dirs: Vec<PathBuf>,
    recycle_bin: bool,
}

#[derive(Serialize, Default)]
struct Found {
    id: &'static str,
    offered: bool,
    files: u64,
    bytes: u64,
    /// Browsers that are open, so their cache was left out.
    open: Vec<&'static str>,
    /// The folder exists but this app may not read it (macOS Trash without Full Disk Access).
    needs_permission: bool,
}

#[allow(clippy::too_many_arguments)]
fn walk(dir: &Path, top: bool, root: &Root, dev: u64, now: SystemTime, plan: &mut Plan, depth: usize, denied: &mut bool) {
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) => {
            if top && e.kind() == std::io::ErrorKind::PermissionDenied {
                *denied = true;
            }
            return;
        }
    };
    for e in rd.flatten() {
        let path = e.path();
        let Ok(m) = std::fs::symlink_metadata(&path) else { continue };
        if is_link(&m) || device(&m) != dev {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if m.is_dir() {
            if !root.recursive || depth >= MAX_DEPTH || (top && root.skip.contains(&name.as_str())) {
                continue;
            }
            walk(&path, false, root, dev, now, plan, depth + 1, denied);
            // Children first, so folders are removed deepest first (only if empty then).
            if old_enough(&m, root.min_age, now) {
                plan.dirs.push(path);
            }
        } else if m.is_file() {
            if root.only.is_some_and(|f| !f(&name)) || owned_by_others(&m) || !old_enough(&m, root.min_age, now) {
                continue;
            }
            plan.files.push((path, m.len(), root.min_age));
        }
    }
}

/// Lower-case names of the running programs.
fn running_programs() -> Vec<String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let out = Command::new("tasklist").args(["/FO", "CSV", "/NH"]).creation_flags(0x0800_0000).output();
        let Ok(out) = out else { return Vec::new() };
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|l| l.split(',').next())
            .map(|s| s.trim_matches('"').to_ascii_lowercase())
            .collect()
    }
    #[cfg(not(windows))]
    {
        let Ok(out) = Command::new("ps").args(["-A", "-o", "comm="]).output() else { return Vec::new() };
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| l.trim().rsplit('/').next().unwrap_or("").to_lowercase())
            .collect()
    }
}

fn process_names(browser: &str) -> &'static [&'static str] {
    match browser {
        "Edge" => &["msedge.exe", "msedge", "microsoft edge"],
        "Chrome" => &["chrome.exe", "chrome", "google-chrome", "google chrome"],
        "Chromium" => &["chromium", "chromium-browser"],
        "Firefox" => &["firefox.exe", "firefox", "firefox-bin"],
        _ => &[],
    }
}

fn scan_one(cat: Cat, running: &[String]) -> (Found, Plan) {
    let mut found = Found { id: cat.id(), offered: offered(cat), ..Default::default() };
    let mut plan = Plan::default();
    if !found.offered {
        return (found, plan);
    }
    #[cfg(windows)]
    if cat == Cat::Trash {
        if let Some((bytes, items)) = recycle_bin::query() {
            found.bytes = bytes;
            found.files = items;
            plan.recycle_bin = items > 0;
        }
        return (found, plan);
    }
    let now = SystemTime::now();
    for root in roots(cat) {
        if let Some(b) = root.browser {
            if process_names(b).iter().any(|p| running.iter().any(|r| r == p)) {
                if !found.open.contains(&b) {
                    found.open.push(b);
                }
                continue;
            }
        }
        let Ok(m) = std::fs::metadata(&root.dir) else {
            if cat == Cat::Trash && root.dir.exists() {
                found.needs_permission = true;
            }
            continue;
        };
        let mut denied = false;
        walk(&root.dir, true, &root, device(&m), now, &mut plan, 0, &mut denied);
        found.needs_permission |= denied;
    }
    found.files = plan.files.len() as u64;
    found.bytes = plan.files.iter().map(|f| f.1).sum();
    (found, plan)
}

#[derive(Serialize, Default)]
struct Cleaned {
    id: &'static str,
    files: u64,
    bytes: u64,
    /// Files that could not be deleted (in use or locked).
    skipped: u64,
}

fn clean_one(cat: Cat, plan: Plan) -> Cleaned {
    let mut done = Cleaned { id: cat.id(), ..Default::default() };
    #[cfg(windows)]
    if plan.recycle_bin {
        let before = recycle_bin::query();
        if recycle_bin::empty() {
            if let Some((bytes, items)) = before {
                done.bytes = bytes;
                done.files = items;
            }
        } else if let Some((_, items)) = before {
            done.skipped = items;
        }
        return done;
    }
    let _ = plan.recycle_bin;
    let now = SystemTime::now();
    for (path, _, min_age) in plan.files {
        // Check again: still a plain file, still old enough.
        let Ok(m) = std::fs::symlink_metadata(&path) else { continue };
        if !m.is_file() || is_link(&m) || !old_enough(&m, min_age, now) {
            continue;
        }
        match std::fs::remove_file(&path) {
            Ok(()) => {
                done.files += 1;
                done.bytes += m.len();
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => done.skipped += 1,
        }
    }
    for dir in plan.dirs {
        // remove_dir only removes empty folders.
        if std::fs::symlink_metadata(&dir).map(|m| m.is_dir() && !is_link(&m)).unwrap_or(false) {
            let _ = std::fs::remove_dir(&dir);
        }
    }
    done
}

#[cfg(windows)]
mod recycle_bin {
    use windows_sys::Win32::UI::Shell::{
        SHEmptyRecycleBinW, SHQueryRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHQUERYRBINFO,
    };

    /// (bytes, items) in the Recycle Bins of all drives.
    pub fn query() -> Option<(u64, u64)> {
        let mut info = SHQUERYRBINFO { cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32, i64Size: 0, i64NumItems: 0 };
        let hr = unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut info) };
        if hr == 0 {
            Some((info.i64Size.max(0) as u64, info.i64NumItems.max(0) as u64))
        } else {
            None
        }
    }

    /// The person already confirmed in the app, so Windows asks nothing more.
    pub fn empty() -> bool {
        let hr = unsafe {
            SHEmptyRecycleBinW(
                std::ptr::null_mut(),
                std::ptr::null(),
                SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
            )
        };
        hr == 0
    }
}

#[derive(Default)]
struct Plans(Mutex<HashMap<Cat, Plan>>);

fn parse_ids(ids: &[String]) -> Vec<Cat> {
    let mut cats: Vec<Cat> = ids.iter().filter_map(|s| Cat::parse(s)).collect();
    cats.dedup();
    cats
}

#[tauri::command]
async fn scan(ids: Vec<String>, plans: tauri::State<'_, Plans>) -> Result<Vec<Found>, String> {
    let cats = parse_ids(&ids);
    let results = tauri::async_runtime::spawn_blocking(move || {
        let running = if cats.contains(&Cat::Browser) { running_programs() } else { Vec::new() };
        cats.into_iter().map(|c| (c, scan_one(c, &running))).collect::<Vec<_>>()
    })
    .await
    .map_err(|e| e.to_string())?;
    let mut map = plans.0.lock().map_err(|_| "busy")?;
    let mut out = Vec::new();
    for (cat, (found, plan)) in results {
        map.insert(cat, plan);
        out.push(found);
    }
    Ok(out)
}

#[tauri::command]
async fn clean(ids: Vec<String>, plans: tauri::State<'_, Plans>) -> Result<Vec<Cleaned>, String> {
    let cats = parse_ids(&ids);
    let work: Vec<(Cat, Plan)> = {
        let mut map = plans.0.lock().map_err(|_| "busy")?;
        cats.into_iter().filter_map(|c| map.remove(&c).map(|p| (c, p))).collect()
    };
    tauri::async_runtime::spawn_blocking(move || work.into_iter().map(|(c, p)| clean_one(c, p)).collect())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn platform() -> &'static str {
    std::env::consts::OS
}

/// Portable: settings live in a small JSON file next to the app
/// (next to the .exe, the .AppImage or the .app bundle).
const SETTINGS_FILE: &str = "soffitta-cleaner.json";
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
    if chain::active() {
        return Ok(()); // a chain step never replaces the person's own settings
    }
    if json.len() > SETTINGS_MAX {
        return Err("too large".into());
    }
    serde_json::from_str::<serde_json::Value>(&json).map_err(|e| e.to_string())?;
    let path = portable_dir().ok_or("no folder")?.join(SETTINGS_FILE);
    std::fs::write(&path, crate::window::carry(&path, &json)).map_err(|e| e.to_string())
}

/// Free and total bytes of the disk that holds the user's home folder, for the bar in the window.
#[tauri::command]
fn disk_space() -> Option<(u64, u64)> {
    // The user's own folder (USERPROFILE on Windows, HOME elsewhere).
    let dir = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)?;
    Some((fs2::available_space(&dir).ok()?, fs2::total_space(&dir).ok()?))
}

mod chain;
mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Plans::default())
        .setup(|app| {
            window::setup(app.handle(), settings_path());
            chain::setup(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![window::win_ready, window::win_zoom, window::win_theme, window::report_problem, scan, clean, platform, disk_space, load_settings, save_settings, chain::chain_step, chain::chain_done])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Junk cleaner");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("soffitta-cleaner-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn the_home_disk_has_a_size() {
        let (free, total) = disk_space().expect("home disk");
        assert!(total > 0 && free <= total);
    }

    #[test]
    fn only_known_ids_are_accepted() {
        assert_eq!(parse_ids(&["temp".into(), "../etc".into(), "browser".into(), "".into()]), vec![Cat::Temp, Cat::Browser]);
        for c in ALL {
            assert_eq!(Cat::parse(c.id()), Some(c));
        }
    }

    #[test]
    fn scan_then_clean_deletes_only_listed_old_files() {
        let d = tmp("basic");
        fs::create_dir_all(d.join("sub/deeper")).unwrap();
        fs::write(d.join("a.tmp"), b"12345").unwrap();
        fs::write(d.join("sub/deeper/b.tmp"), b"123").unwrap();
        let root = Root::new(d.clone(), 0);
        let mut plan = Plan::default();
        let mut denied = false;
        let dev = device(&fs::metadata(&d).unwrap());
        walk(&d, true, &root, dev, SystemTime::now(), &mut plan, 0, &mut denied);
        assert_eq!(plan.files.len(), 2);
        assert_eq!(plan.files.iter().map(|f| f.1).sum::<u64>(), 8);
        // A file created after the scan is not touched.
        fs::write(d.join("new.tmp"), b"x").unwrap();
        let done = clean_one(Cat::Temp, plan);
        assert_eq!((done.files, done.bytes, done.skipped), (2, 8, 0));
        assert!(d.join("new.tmp").exists());
        assert!(!d.join("sub").exists(), "empty folders are removed");
        assert!(d.exists(), "the category folder itself stays");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn young_files_are_kept() {
        let d = tmp("age");
        fs::write(d.join("fresh.tmp"), b"abc").unwrap();
        let root = Root::new(d.clone(), DAY);
        let mut plan = Plan::default();
        let mut denied = false;
        let dev = device(&fs::metadata(&d).unwrap());
        walk(&d, true, &root, dev, SystemTime::now(), &mut plan, 0, &mut denied);
        assert!(plan.files.is_empty());
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_never_followed() {
        let d = tmp("link");
        let outside = tmp("outside");
        fs::write(outside.join("keep.txt"), b"precious").unwrap();
        std::os::unix::fs::symlink(&outside, d.join("dir-link")).unwrap();
        std::os::unix::fs::symlink(outside.join("keep.txt"), d.join("file-link")).unwrap();
        let root = Root::new(d.clone(), 0);
        let mut plan = Plan::default();
        let mut denied = false;
        let dev = device(&fs::metadata(&d).unwrap());
        walk(&d, true, &root, dev, SystemTime::now(), &mut plan, 0, &mut denied);
        assert!(plan.files.is_empty());
        clean_one(Cat::Temp, plan);
        assert!(outside.join("keep.txt").exists());
        assert!(d.join("file-link").symlink_metadata().is_ok());
        fs::remove_dir_all(&d).unwrap();
        fs::remove_dir_all(&outside).unwrap();
    }

    #[test]
    fn name_filter_and_skip_work() {
        let d = tmp("filter");
        fs::create_dir_all(d.join("DiagnosticReports")).unwrap();
        fs::write(d.join("DiagnosticReports/x.log"), b"1").unwrap();
        fs::write(d.join("thumbcache_32.db"), b"12").unwrap();
        fs::write(d.join("other.db"), b"123").unwrap();
        let mut root = Root::new(d.clone(), 0);
        root.only = Some(|n| n.starts_with("thumbcache_"));
        root.skip = &["DiagnosticReports"];
        let mut plan = Plan::default();
        let mut denied = false;
        let dev = device(&fs::metadata(&d).unwrap());
        walk(&d, true, &root, dev, SystemTime::now(), &mut plan, 0, &mut denied);
        assert_eq!(plan.files.len(), 1);
        assert!(plan.files[0].0.ends_with("thumbcache_32.db"));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn every_category_scans_without_error() {
        let running = running_programs();
        for c in ALL {
            let (found, _) = scan_one(c, &running);
            assert_eq!(found.id, c.id());
        }
    }
}
