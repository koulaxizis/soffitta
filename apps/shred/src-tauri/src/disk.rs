//! What kind of disk a file is on, so the window can warn clearly where overwriting is not enough.
//! "hdd": a spinning disk (overwriting works); "flash": an SSD, a USB stick or a memory card
//! (the disk may keep old copies inside); "unknown": it could not be told. Read-only.

use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Hdd,
    Flash,
    Unknown,
}

/// The worst of several: flash, then unknown, then hdd.
pub fn worst(kinds: impl IntoIterator<Item = Kind>) -> Kind {
    let mut out = Kind::Hdd;
    let mut any = false;
    for k in kinds {
        any = true;
        out = match (out, k) {
            (Kind::Flash, _) | (_, Kind::Flash) => Kind::Flash,
            (Kind::Unknown, _) | (_, Kind::Unknown) => Kind::Unknown,
            _ => Kind::Hdd,
        };
    }
    if any {
        out
    } else {
        Kind::Unknown
    }
}

/// Linux: the block device from the file's st_dev, then its queue/rotational and removable flags.
#[cfg(all(unix, not(target_os = "macos")))]
pub fn kind_of(path: &Path) -> Kind {
    use std::os::unix::fs::MetadataExt;
    let Ok(m) = std::fs::metadata(path) else { return Kind::Unknown };
    let dev = m.dev();
    let major = ((dev >> 8) & 0xfff) | ((dev >> 32) & !0xfff);
    let minor = (dev & 0xff) | ((dev >> 12) & !0xff);
    let Ok(dir) = std::fs::canonicalize(format!("/sys/dev/block/{major}:{minor}")) else { return Kind::Unknown };
    // A partition (sda1) has its flags on the disk (sda) one folder up.
    let read = |name: &str| -> Option<String> {
        [dir.join(name), dir.parent()?.join(name)].iter().find_map(|p| std::fs::read_to_string(p).ok()).map(|s| s.trim().to_string())
    };
    if read("removable").as_deref() == Some("1") {
        return Kind::Flash;
    }
    match read("queue/rotational").as_deref() {
        Some("0") => Kind::Flash,
        Some("1") => Kind::Hdd,
        _ => Kind::Unknown,
    }
}

/// macOS: `df` names the device, `diskutil info -plist` says SolidState / Removable.
#[cfg(target_os = "macos")]
pub fn kind_of(path: &Path) -> Kind {
    use std::process::Command;
    let Ok(out) = Command::new("/bin/df").arg(path).output() else { return Kind::Unknown };
    let text = String::from_utf8_lossy(&out.stdout);
    let Some(dev) = text.lines().nth(1).and_then(|l| l.split_whitespace().next()).filter(|d| d.starts_with("/dev/")) else {
        return Kind::Unknown;
    };
    let Ok(info) = Command::new("/usr/sbin/diskutil").args(["info", "-plist", dev]).output() else { return Kind::Unknown };
    plist_kind(&String::from_utf8_lossy(&info.stdout))
}

/// The value after <key>name</key> in a plist: Some(true) / Some(false) / None.
#[cfg(any(target_os = "macos", test))]
fn plist_bool(plist: &str, name: &str) -> Option<bool> {
    let at = plist.find(&format!("<key>{name}</key>"))?;
    let rest = plist[at..].split_once("</key>")?.1.trim_start();
    if rest.starts_with("<true/>") {
        Some(true)
    } else if rest.starts_with("<false/>") {
        Some(false)
    } else {
        None
    }
}

#[cfg(any(target_os = "macos", test))]
fn plist_kind(plist: &str) -> Kind {
    if plist_bool(plist, "RemovableMedia") == Some(true) || plist_bool(plist, "Internal") == Some(false) {
        return Kind::Flash;
    }
    match plist_bool(plist, "SolidState") {
        Some(true) => Kind::Flash,
        Some(false) => Kind::Hdd,
        None => Kind::Unknown,
    }
}

/// Windows: not told here (most computers now have an SSD); the window then warns anyway.
#[cfg(windows)]
pub fn kind_of(_path: &Path) -> Kind {
    Kind::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worst_kind_wins() {
        assert_eq!(worst([Kind::Hdd, Kind::Hdd]), Kind::Hdd);
        assert_eq!(worst([Kind::Hdd, Kind::Unknown]), Kind::Unknown);
        assert_eq!(worst([Kind::Unknown, Kind::Flash, Kind::Hdd]), Kind::Flash);
        assert_eq!(worst([]), Kind::Unknown);
    }

    #[test]
    fn mac_plist_is_read() {
        let ssd = "<dict>\n\t<key>Internal</key>\n\t<true/>\n\t<key>SolidState</key>\n\t<true/>\n</dict>";
        let hdd = "<key>Internal</key><true/><key>SolidState</key><false/>";
        let usb = "<key>Internal</key><false/><key>SolidState</key><false/>";
        assert_eq!(plist_kind(ssd), Kind::Flash);
        assert_eq!(plist_kind(hdd), Kind::Hdd);
        assert_eq!(plist_kind(usb), Kind::Flash);
        assert_eq!(plist_kind(""), Kind::Unknown);
    }

    #[test]
    fn any_path_gets_an_answer() {
        let _ = kind_of(&std::env::temp_dir());
        assert_eq!(kind_of(Path::new("/no/such/place/at/all")), Kind::Unknown);
    }
}
