//! The Trash (Recycle Bin): what is in it, the names the items had before, and the small
//! record each system keeps beside an item (removed with it).
//!
//! - Linux (freedesktop): ~/.local/share/Trash/files/<name>, record info/<name>.trashinfo
//! - macOS: ~/.Trash/<name> (the system may refuse to list it without "Full Disk Access")
//! - Windows: <drive>:\$Recycle.Bin\<user SID>\$R…, record $I… with the original path

use std::path::{Path, PathBuf};

/// The folders that hold the items in the Trash (only ones that exist).
pub fn folders() -> Vec<PathBuf> {
    let mut v = Vec::new();
    #[cfg(target_os = "linux")]
    {
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| super::home().map(|h| h.join(".local/share")));
        if let Some(d) = data {
            v.push(d.join("Trash/files"));
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(h) = super::home() {
            v.push(h.join(".Trash"));
        }
    }
    #[cfg(windows)]
    {
        // The user's own folder in each drive's Recycle Bin: the only one they can open.
        for letter in b'C'..=b'Z' {
            let bin = PathBuf::from(format!("{}:\\$Recycle.Bin", letter as char));
            let Ok(rd) = std::fs::read_dir(&bin) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if e.file_name().to_string_lossy().starts_with("S-1-") && std::fs::read_dir(&p).is_ok() {
                    v.push(p);
                }
            }
        }
    }
    v.retain(|p| p.is_dir());
    v
}

/// Is `p` an item right inside a Trash folder?
fn in_trash(p: &Path) -> bool {
    p.parent().map(|parent| folders().iter().any(|f| f == parent)).unwrap_or(false)
}

/// The items in the Trash (their paths). Err("access") when the system does not let us look.
pub fn items() -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let mut refused = false;
    for f in folders() {
        match std::fs::read_dir(&f) {
            Ok(rd) => {
                for e in rd.flatten() {
                    let name = e.file_name().to_string_lossy().into_owned();
                    // Windows: only the $R… items; their $I… records go with them. desktop.ini stays.
                    if cfg!(windows) && !name.starts_with("$R") {
                        continue;
                    }
                    if cfg!(target_os = "macos") && name == ".DS_Store" {
                        continue;
                    }
                    out.push(e.path());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => refused = true,
            Err(_) => {}
        }
    }
    if out.is_empty() && refused {
        return Err("access".into());
    }
    out.sort();
    Ok(out)
}

/// The record that goes with a Trash item, when it has one.
pub fn record(p: &Path) -> Option<PathBuf> {
    if !in_trash(p) {
        return None;
    }
    let name = p.file_name()?.to_string_lossy().into_owned();
    if cfg!(windows) {
        let rest = name.strip_prefix("$R")?;
        return Some(p.with_file_name(format!("$I{rest}")));
    }
    if cfg!(target_os = "linux") {
        return Some(p.parent()?.parent()?.join("info").join(format!("{name}.trashinfo")));
    }
    None
}

/// The name the item had before it went to the Trash (Windows keeps it in the $I record).
pub fn original_name(p: &Path) -> Option<String> {
    if !cfg!(windows) {
        return None;
    }
    let bytes = std::fs::read(record(p)?).ok()?;
    windows_record_name(&bytes)
}

/// The original path's file name from a Windows $I record (version 1 or 2).
pub fn windows_record_name(b: &[u8]) -> Option<String> {
    let version = u64::from_le_bytes(b.get(0..8)?.try_into().ok()?);
    let utf16 = match version {
        1 => b.get(24..24 + 520)?,
        2 => {
            let chars = u32::from_le_bytes(b.get(24..28)?.try_into().ok()?) as usize;
            b.get(28..28 + chars.checked_mul(2)?)?
        }
        _ => return None,
    };
    let units: Vec<u16> = utf16.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&u| u != 0).collect();
    let full = String::from_utf16(&units).ok()?;
    full.rsplit(['\\', '/']).next().filter(|s| !s.is_empty()).map(|s| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_windows_records() {
        let name = "C:\\Users\\maria\\Desktop\\Φορολογικά.pdf";
        let units: Vec<u16> = name.encode_utf16().chain([0]).collect();
        let mut v2 = Vec::new();
        v2.extend(2u64.to_le_bytes());
        v2.extend(1234u64.to_le_bytes());
        v2.extend(0u64.to_le_bytes());
        v2.extend((units.len() as u32).to_le_bytes());
        for u in &units {
            v2.extend(u.to_le_bytes());
        }
        assert_eq!(windows_record_name(&v2).unwrap(), "Φορολογικά.pdf");
        let mut v1 = Vec::new();
        v1.extend(1u64.to_le_bytes());
        v1.extend(1234u64.to_le_bytes());
        v1.extend(0u64.to_le_bytes());
        let mut fixed = vec![0u8; 520];
        for (i, u) in units.iter().enumerate() {
            fixed[i * 2..i * 2 + 2].copy_from_slice(&u.to_le_bytes());
        }
        v1.extend(fixed);
        assert_eq!(windows_record_name(&v1).unwrap(), "Φορολογικά.pdf");
        assert!(windows_record_name(&[9; 40]).is_none());
        assert!(windows_record_name(&[]).is_none());
    }

    #[test]
    fn listing_never_panics() {
        let _ = items();
        let _ = folders();
    }
}
