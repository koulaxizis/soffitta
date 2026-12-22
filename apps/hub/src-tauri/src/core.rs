//! The Hub's engine, without a window: names, downloads with SHA-256, putting files in place,
//! records of what is installed, desktop shortcuts. lib.rs hands it to the page.
//!
//! Safety rules:
//! - Files come only from this repository's GitHub Releases. The URL is built here from a checked
//!   tool id, version and file name; the catalog's own URLs are never followed.
//! - A download is kept only when its size and SHA-256 match the catalog; otherwise it is deleted.
//! - Only the Hub's own file names are written or removed (Soffitta-<Name>.exe / .AppImage,
//!   "Soffitta <Name>.app"), and only inside the tools folder (or the Hub's own file when it updates
//!   itself). A tool's settings file is never touched.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub const RELEASES: &str = "https://github.com/koulaxizis/soffitta/releases/download";
pub const CATALOGS: [&str; 2] = [
    "https://soffitta.site/catalog.json",
    "https://raw.githubusercontent.com/koulaxizis/soffitta/main/catalog.json",
];
pub const RECORDS_FILE: &str = "soffitta-hub-installed.json";
pub const CATALOG_CACHE: &str = "soffitta-hub-catalog.json";
const CATALOG_MAX: u64 = 8 * 1024 * 1024;
const FILE_MAX: u64 = 400 * 1024 * 1024;

pub type Res<T> = Result<T, String>;

/// "windows", "macos" or "linux" (the catalog's keys).
pub fn os() -> &'static str {
    match std::env::consts::OS {
        "windows" => "windows",
        "macos" => "macos",
        _ => "linux",
    }
}

fn suffix(os: &str) -> &'static str {
    match os {
        "windows" => "-windows-x64.exe",
        "macos" => "-macos-universal.zip",
        _ => "-linux-x86_64.AppImage",
    }
}

/// Where downloads come from. SOFFITTA_HUB_RELEASES points tests at a local server.
pub fn releases_base() -> String {
    std::env::var("SOFFITTA_HUB_RELEASES").unwrap_or_else(|_| RELEASES.to_string())
}

pub fn catalog_urls() -> Vec<String> {
    match std::env::var("SOFFITTA_HUB_CATALOG") {
        Ok(u) => vec![u],
        Err(_) => CATALOGS.iter().map(|s| s.to_string()).collect(),
    }
}

pub fn valid_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 20 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

pub fn valid_version(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| !p.is_empty() && p.len() <= 5 && p.bytes().all(|b| b.is_ascii_digit()))
}

pub fn valid_sha(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// "Soffitta-Shutdown-1.1.0-windows-x64.exe" → "Shutdown", if it is a release file for `os`
/// at `version`.
pub fn label_of(name: &str, version: &str, os: &str) -> Option<String> {
    let rest = name.strip_prefix("Soffitta-")?;
    let rest = rest.strip_suffix(suffix(os))?;
    let label = rest.strip_suffix(&format!("-{version}"))?;
    let ok = !label.is_empty()
        && label.len() <= 30
        && label.bytes().all(|b| b.is_ascii_alphanumeric())
        && label.as_bytes()[0].is_ascii_uppercase();
    ok.then(|| label.to_string())
}

/// The file name a tool has in the tools folder; it stays the same across versions so shortcuts
/// keep working.
pub fn installed_name(label: &str, os: &str) -> String {
    match os {
        "windows" => format!("Soffitta-{label}.exe"),
        "macos" => format!("Soffitta {label}.app"),
        _ => format!("Soffitta-{label}.AppImage"),
    }
}

// ---------------------------------------------------------------- records

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Record {
    pub version: String,
    pub file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<String>,
}

pub type Records = BTreeMap<String, Record>;

pub fn read_records(dir: &Path) -> Records {
    fs::read_to_string(dir.join(RECORDS_FILE))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn write_records(dir: &Path, r: &Records) -> Res<()> {
    let text = serde_json::to_string_pretty(r).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!("{RECORDS_FILE}.tmp"));
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, dir.join(RECORDS_FILE)).map_err(|e| e.to_string())
}

/// A record whose file is gone (deleted by hand) no longer counts.
pub fn present(dir: &Path, rec: &Record) -> bool {
    !rec.file.contains(['/', '\\']) && dir.join(&rec.file).exists()
}

// ---------------------------------------------------------------- network

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .try_proxy_from_env(true)
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .user_agent(concat!("SoffittaHub/", env!("CARGO_PKG_VERSION")))
        .build()
}

fn read_capped(mut r: impl Read, max: u64) -> Res<Vec<u8>> {
    let mut buf = Vec::new();
    r.by_ref().take(max + 1).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    if buf.len() as u64 > max {
        return Err("too large".into());
    }
    Ok(buf)
}

/// The first catalog that answers and parses, as text.
pub fn fetch_catalog() -> Res<String> {
    let mut last = String::from("no address");
    for url in catalog_urls() {
        match agent().get(&url).call() {
            Ok(resp) => {
                let body = read_capped(resp.into_reader(), CATALOG_MAX)?;
                let text = String::from_utf8(body).map_err(|e| e.to_string())?;
                let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
                if v.get("tools").map(|t| t.is_array()).unwrap_or(false) {
                    return Ok(text);
                }
                last = "not a catalog".into();
            }
            Err(e) => last = e.to_string(),
        }
    }
    Err(last)
}

/// Downloads `url` into `dest`, hashing as it goes. Keeps the file only when size and SHA-256
/// match. `progress(done, total)` is called every 256 KB or so.
pub fn download(url: &str, size: u64, sha256: &str, dest: &Path, mut progress: impl FnMut(u64, u64)) -> Res<()> {
    if size == 0 || size > FILE_MAX || !valid_sha(sha256) {
        return Err("bad catalog entry".into());
    }
    let resp = agent().get(url).call().map_err(|e| e.to_string())?;
    let mut reader = resp.into_reader().take(size + 1);
    let mut out = fs::File::create(dest).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let (mut done, mut shown) = (0u64, 0u64);
    let result = (|| -> Res<()> {
        loop {
            let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            done += n as u64;
            if done > size {
                return Err("the file is larger than expected".into());
            }
            hasher.update(&buf[..n]);
            out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            if done - shown >= 256 * 1024 || done == size {
                shown = done;
                progress(done, size);
            }
        }
        out.flush().map_err(|e| e.to_string())?;
        if done != size {
            return Err("the download stopped early".into());
        }
        let got: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if got != sha256 {
            return Err("sha256".into());
        }
        Ok(())
    })();
    drop(out);
    if result.is_err() {
        let _ = fs::remove_file(dest);
    }
    result
}

// ---------------------------------------------------------------- putting files in place

fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Moves the old file out of the way (a running .exe can be renamed but not overwritten),
/// puts the new one in its place and tries to delete the old one.
pub fn replace_file(part: &Path, target: &Path) -> Res<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(part, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    let mut old = None;
    if target.exists() && cfg!(windows) {
        let o = target.with_file_name(format!(
            "{}.old-{}",
            target.file_name().unwrap_or_default().to_string_lossy(),
            stamp()
        ));
        fs::rename(target, &o).map_err(|e| e.to_string())?;
        old = Some(o);
    }
    if let Err(e) = fs::rename(part, target) {
        if let Some(o) = &old {
            let _ = fs::rename(o, target);
        }
        return Err(e.to_string());
    }
    if let Some(o) = old {
        let _ = fs::remove_file(o);
    }
    Ok(())
}

/// macOS: unpacks the zip next to `target` with ditto and swaps the .app in.
pub fn replace_app(zip: &Path, target: &Path) -> Res<()> {
    let dir = target.parent().ok_or("no folder")?;
    let tmp = dir.join(format!(".soffitta-unpack-{}", stamp()));
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let result = (|| -> Res<()> {
        let ok = Command::new("/usr/bin/ditto")
            .arg("-x")
            .arg("-k")
            .arg(zip)
            .arg(&tmp)
            .status()
            .map_err(|e| e.to_string())?
            .success();
        if !ok {
            return Err("could not unpack".into());
        }
        let apps: Vec<PathBuf> = fs::read_dir(&tmp)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().map(|x| x == "app").unwrap_or(false) && p.is_dir())
            .collect();
        let [new_app] = apps.as_slice() else {
            return Err("unexpected zip contents".into());
        };
        let old = tmp.join("old.app");
        if target.exists() {
            fs::rename(target, &old).map_err(|e| e.to_string())?;
        }
        if let Err(e) = fs::rename(new_app, target) {
            if old.exists() {
                let _ = fs::rename(&old, target);
            }
            return Err(e.to_string());
        }
        let _ = Command::new("/usr/bin/xattr").arg("-dr").arg("com.apple.quarantine").arg(target).status();
        Ok(())
    })();
    let _ = fs::remove_dir_all(&tmp);
    let _ = fs::remove_file(zip);
    result
}

pub fn put_in_place(part: &Path, target: &Path, os: &str) -> Res<()> {
    if os == "macos" {
        replace_app(part, target)
    } else {
        replace_file(part, target)
    }
}

/// Leftovers of an interrupted download or of a replaced running .exe.
pub fn clean_leftovers(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.starts_with("Soffitta") && !name.starts_with(".soffitta-") {
            continue;
        }
        if name.contains(".old-") || name.ends_with(".part") {
            let _ = fs::remove_file(e.path());
        } else if name.starts_with(".soffitta-unpack-") {
            let _ = fs::remove_dir_all(e.path());
        }
    }
}

/// Removes an installed tool's file (or .app folder). Its settings file stays.
pub fn remove_installed(dir: &Path, file: &str) -> Res<()> {
    if file.contains(['/', '\\']) || !file.starts_with("Soffitta") {
        return Err("not a Soffitta file".into());
    }
    let p = dir.join(file);
    if p.is_dir() {
        fs::remove_dir_all(&p).map_err(|e| e.to_string())
    } else if p.exists() {
        fs::remove_file(&p).map_err(|e| e.to_string())
    } else {
        Ok(())
    }
}

// ---------------------------------------------------------------- opening things

#[cfg(windows)]
fn hidden(cmd: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000) // CREATE_NO_WINDOW
}
#[cfg(not(windows))]
fn hidden(cmd: &mut Command) -> &mut Command {
    cmd
}

pub fn launch(path: &Path) -> Res<()> {
    let mut cmd = if os() == "macos" {
        let mut c = Command::new("/usr/bin/open");
        c.arg(path);
        c
    } else {
        Command::new(path)
    };
    if let Some(dir) = path.parent() {
        cmd.current_dir(dir);
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn open_folder(path: &Path) -> Res<()> {
    let prog = match os() {
        "windows" => "explorer",
        "macos" => "/usr/bin/open",
        _ => "xdg-open",
    };
    Command::new(prog).arg(path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- desktop shortcuts

/// A safe shortcut name from a tool's display name.
pub fn shortcut_name(title: &str) -> String {
    let s: String = title
        .chars()
        .filter(|c| !c.is_control() && !"/\\:*?\"<>|".contains(*c))
        .take(60)
        .collect();
    let s = s.trim().trim_matches('.').trim().to_string();
    if s.is_empty() { "Soffitta".into() } else { s }
}

fn desktop_dir() -> Option<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
    if os() == "linux" {
        if let Ok(o) = Command::new("xdg-user-dir").arg("DESKTOP").output() {
            let p = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if !p.is_empty() && Path::new(&p).is_dir() && Path::new(&p) != Path::new(&home) {
                return Some(PathBuf::from(p));
            }
        }
    }
    let d = PathBuf::from(home).join("Desktop");
    d.is_dir().then_some(d)
}

fn desktop_entry_quote(p: &str) -> String {
    let mut s = String::from("\"");
    for c in p.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            s.push('\\');
        }
        s.push(c);
    }
    s.push('"');
    s
}

pub fn make_shortcut(target: &Path, name: &str, id: &str) -> Res<()> {
    match os() {
        "windows" => {
            let script = "$d=[Environment]::GetFolderPath('Desktop');\
                $s=(New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $d ($env:SOFFITTA_NAME+'.lnk')));\
                $s.TargetPath=$env:SOFFITTA_TARGET;$s.WorkingDirectory=$env:SOFFITTA_DIR;$s.Save()";
            let ok = hidden(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", script]))
                .env("SOFFITTA_NAME", name)
                .env("SOFFITTA_TARGET", target)
                .env("SOFFITTA_DIR", target.parent().unwrap_or(target))
                .status()
                .map_err(|e| e.to_string())?
                .success();
            ok.then_some(()).ok_or_else(|| "shortcut".to_string())
        }
        "macos" => {
            let link = desktop_dir().ok_or("no desktop")?.join(format!("{name}.app"));
            let _ = fs::remove_file(&link);
            #[cfg(unix)]
            std::os::unix::fs::symlink(target, &link).map_err(|e| e.to_string())?;
            Ok(())
        }
        _ => {
            let file = desktop_dir().ok_or("no desktop")?.join(format!("soffitta-{id}.desktop"));
            let entry = format!(
                "[Desktop Entry]\nType=Application\nName={}\nExec={}\nTerminal=false\nCategories=Utility;\n",
                name.replace('\n', " "),
                desktop_entry_quote(&target.to_string_lossy())
            );
            fs::write(&file, entry).map_err(|e| e.to_string())?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(&file, fs::Permissions::from_mode(0o755));
            }
            let _ = Command::new("gio").arg("set").arg(&file).arg("metadata::trusted").arg("true").status();
            Ok(())
        }
    }
}

pub fn remove_shortcut(name: &str, id: &str) {
    match os() {
        "windows" => {
            let script = "$d=[Environment]::GetFolderPath('Desktop');\
                Remove-Item -LiteralPath (Join-Path $d ($env:SOFFITTA_NAME+'.lnk')) -ErrorAction SilentlyContinue";
            let _ = hidden(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", script]))
                .env("SOFFITTA_NAME", name)
                .status();
        }
        "macos" => {
            if let Some(d) = desktop_dir() {
                let link = d.join(format!("{name}.app"));
                // Only our own symbolic link, never a real app.
                if fs::symlink_metadata(&link).map(|m| m.file_type().is_symlink()).unwrap_or(false) {
                    let _ = fs::remove_file(link);
                }
            }
        }
        _ => {
            if let Some(d) = desktop_dir() {
                let _ = fs::remove_file(d.join(format!("soffitta-{id}.desktop")));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn names() {
        assert_eq!(label_of("Soffitta-Shutdown-1.1.0-windows-x64.exe", "1.1.0", "windows").as_deref(), Some("Shutdown"));
        assert_eq!(label_of("Soffitta-SysInfo-1.1.0-linux-x86_64.AppImage", "1.1.0", "linux").as_deref(), Some("SysInfo"));
        assert_eq!(label_of("Soffitta-Hub-2.0.10-macos-universal.zip", "2.0.10", "macos").as_deref(), Some("Hub"));
        assert_eq!(label_of("Soffitta-Shutdown-1.1.0-windows-x64.exe", "1.2.0", "windows"), None);
        assert_eq!(label_of("Soffitta-Shutdown-1.1.0-windows-x64.exe", "1.1.0", "linux"), None);
        assert_eq!(label_of("Soffitta-../x-1.1.0-windows-x64.exe", "1.1.0", "windows"), None);
        assert_eq!(label_of("Other-Shutdown-1.1.0-windows-x64.exe", "1.1.0", "windows"), None);
        assert_eq!(installed_name("Shutdown", "windows"), "Soffitta-Shutdown.exe");
        assert_eq!(installed_name("Shutdown", "macos"), "Soffitta Shutdown.app");
        assert_eq!(installed_name("Shutdown", "linux"), "Soffitta-Shutdown.AppImage");
        assert!(valid_id("sysinfo") && !valid_id("../x") && !valid_id(""));
        assert!(valid_version("1.10.0") && !valid_version("1.1") && !valid_version("1.1.x"));
        assert_eq!(shortcut_name("Κλείσιμο: υπολογιστή?"), "Κλείσιμο υπολογιστή");
        assert_eq!(shortcut_name("../"), "Soffitta");
        assert_eq!(desktop_entry_quote("/a b/$x\"y"), "\"/a b/\\$x\\\"y\"");
    }

    fn serve(body: Vec<u8>) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        thread::spawn(move || {
            if let Ok((mut s, _)) = l.accept() {
                let mut req = [0u8; 2048];
                let _ = s.read(&mut req);
                let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = s.write_all(head.as_bytes());
                let _ = s.write_all(&body);
            }
        });
        format!("http://{addr}/f")
    }

    fn sha(b: &[u8]) -> String {
        Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
    }

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("soffitta-hub-test-{tag}-{}", stamp()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn download_checks_sha_and_size() {
        let dir = tmpdir("dl");
        let body = b"hello soffitta".to_vec();
        let part = dir.join("Soffitta-X.exe.part");
        let mut seen = 0;
        download(&serve(body.clone()), body.len() as u64, &sha(&body), &part, |d, _| seen = d).unwrap();
        assert_eq!(fs::read(&part).unwrap(), body);
        assert_eq!(seen, body.len() as u64);

        let part2 = dir.join("bad.part");
        let wrong = sha(b"other");
        let e = download(&serve(body.clone()), body.len() as u64, &wrong, &part2, |_, _| {}).unwrap_err();
        assert_eq!(e, "sha256");
        assert!(!part2.exists(), "a file that fails the check is deleted");

        let e = download(&serve(body.clone()), 4, &sha(&body), &part2, |_, _| {}).unwrap_err();
        assert!(e.contains("larger"));
        assert!(!part2.exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn replace_and_records() {
        let dir = tmpdir("rep");
        let target = dir.join(installed_name("Demo", "linux"));
        fs::write(&target, b"old").unwrap();
        let part = dir.join("Soffitta-Demo.part");
        fs::write(&part, b"new").unwrap();
        replace_file(&part, &target).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"new");
        assert!(!part.exists());

        let mut r = Records::new();
        r.insert("demo".into(), Record { version: "1.0.0".into(), file: "Soffitta-Demo.AppImage".into(), shortcut: None });
        write_records(&dir, &r).unwrap();
        let back = read_records(&dir);
        assert_eq!(back, r);
        assert!(present(&dir, &back["demo"]));

        fs::write(dir.join("Soffitta-Demo.exe.old-1"), b"x").unwrap();
        fs::write(dir.join("Soffitta-Other.part"), b"x").unwrap();
        fs::write(dir.join("my-notes.part"), b"x").unwrap();
        clean_leftovers(&dir);
        assert!(!dir.join("Soffitta-Demo.exe.old-1").exists());
        assert!(!dir.join("Soffitta-Other.part").exists());
        assert!(dir.join("my-notes.part").exists(), "files that are not ours stay");

        assert!(remove_installed(&dir, "../etc").is_err());
        assert!(remove_installed(&dir, "my-notes.part").is_err());
        remove_installed(&dir, "Soffitta-Demo.AppImage").unwrap();
        assert!(!target.exists());
        let _ = fs::remove_dir_all(dir);
    }
    /// Against the real catalog and GitHub Releases: cargo test -- --ignored real_release
    #[test]
    #[ignore]
    fn real_release() {
        let cat: serde_json::Value = serde_json::from_str(&fetch_catalog().unwrap()).unwrap();
        let tool = &cat["tools"].as_array().unwrap().iter().find(|t| t["id"] == "qr").unwrap();
        let f = &tool["files"]["windows"];
        let (name, version) = (f["name"].as_str().unwrap(), tool["version"].as_str().unwrap());
        assert_eq!(label_of(name, version, "windows").as_deref(), Some("QR"));
        let dir = tmpdir("real");
        let part = dir.join("Soffitta-QR.part");
        let url = format!("{}/qr-v{version}/{name}", releases_base());
        download(&url, f["size"].as_u64().unwrap(), f["sha256"].as_str().unwrap(), &part, |_, _| {}).unwrap();
        replace_file(&part, &dir.join(installed_name("QR", "windows"))).unwrap();
        assert!(dir.join("Soffitta-QR.exe").exists());
        let _ = fs::remove_dir_all(dir);
    }
}
