//! Soffitta System info: what tech support asks for, on one page (computer, system, model,
//! processor, memory, disks, network addresses, screens, uptime), with Copy all and Save as
//! text. Read only, and nothing goes on the internet (no public IP lookup).

mod battery;
mod settings;

use std::net::IpAddr;
use sysinfo::{Disks, System};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

#[derive(serde::Serialize)]
struct DiskInfo {
    mount: String,
    name: String,
    fs: String,
    total: f64,
    free: f64,
    removable: bool,
}

#[derive(serde::Serialize)]
struct Address {
    adapter: String,
    ip: String,
    v6: bool,
}

#[derive(serde::Serialize)]
struct Screen {
    width: u32,
    height: u32,
    scale: f64,
    primary: bool,
}

#[derive(serde::Serialize)]
struct Info {
    computer: String,
    user: String,
    os: String,
    os_version: String,
    kernel: String,
    arch: String,
    maker: String,
    model: String,
    cpu: String,
    cores: usize,
    threads: usize,
    ram_total: f64,
    ram_free: f64,
    uptime: u64,
    disks: Vec<DiskInfo>,
    addresses: Vec<Address>,
    screens: Vec<Screen>,
}

/// (maker, model) of the computer, where the system tells it.
#[cfg(windows)]
fn maker_model() -> (String, String) {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    let key = winreg::RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey("HARDWARE\\DESCRIPTION\\System\\BIOS");
    match key {
        Ok(k) => (
            k.get_value::<String, _>("SystemManufacturer").unwrap_or_default(),
            k.get_value::<String, _>("SystemProductName").unwrap_or_default(),
        ),
        Err(_) => (String::new(), String::new()),
    }
}

#[cfg(target_os = "macos")]
fn maker_model() -> (String, String) {
    let model = std::process::Command::new("/usr/sbin/sysctl")
        .args(["-n", "hw.model"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    ("Apple".into(), model)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn maker_model() -> (String, String) {
    let read = |f: &str| {
        std::fs::read_to_string(format!("/sys/class/dmi/id/{f}")).map(|s| s.trim().to_string()).unwrap_or_default()
    };
    let model = [read("product_name"), read("product_version")]
        .into_iter()
        .filter(|s| !s.is_empty() && !is_filler(s))
        .collect::<Vec<_>>()
        .join(" ");
    (read("sys_vendor"), model)
}

/// Placeholder text some firmware leaves in these fields.
fn is_filler(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    ["to be filled", "system product name", "system manufacturer", "default string", "not specified", "none", "o.e.m."]
        .iter()
        .any(|f| l.contains(f))
}

/// Disks worth showing: real ones with space, without the system's own small mounts.
fn keep_disk(mount: &str, fs: &str, total: u64) -> bool {
    if total < 256 * 1024 * 1024 {
        return false;
    }
    let fs = fs.to_ascii_lowercase();
    if ["squashfs", "tmpfs", "devtmpfs", "overlay", "efivarfs", "autofs"].contains(&fs.as_str()) {
        return false;
    }
    !(mount.starts_with("/snap/")
        || mount.starts_with("/boot")
        || mount.starts_with("/System/Volumes/")
        || mount.starts_with("/private/var/vm")
        || mount.starts_with("/run/")
        || mount.starts_with("/var/lib/docker"))
}

/// Addresses that help (no loopback, no link-local), IPv4 first.
fn useful(ip: &IpAddr) -> bool {
    if ip.is_loopback() || ip.is_unspecified() {
        return false;
    }
    match ip {
        IpAddr::V4(v4) => !v4.is_link_local(),
        IpAddr::V6(v6) => (v6.segments()[0] & 0xffc0) != 0xfe80,
    }
}

#[tauri::command]
fn info(app: AppHandle) -> Info {
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_cpu_all();
    let cpus = sys.cpus();
    let cpu = cpus.first().map(|c| c.brand().trim().to_string()).unwrap_or_default();

    let mut disks: Vec<DiskInfo> = Disks::new_with_refreshed_list()
        .list()
        .iter()
        .filter(|d| keep_disk(&d.mount_point().to_string_lossy(), &d.file_system().to_string_lossy(), d.total_space()))
        .map(|d| DiskInfo {
            mount: d.mount_point().to_string_lossy().into_owned(),
            name: d.name().to_string_lossy().into_owned(),
            fs: d.file_system().to_string_lossy().into_owned(),
            total: d.total_space() as f64,
            free: d.available_space() as f64,
            removable: d.is_removable(),
        })
        .collect();
    disks.sort_by(|a, b| a.mount.cmp(&b.mount));
    disks.dedup_by(|a, b| a.name == b.name && a.total == b.total && !a.name.is_empty());

    let mut addresses: Vec<Address> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|i| useful(&i.ip()))
        .map(|i| Address { adapter: i.name.clone(), ip: i.ip().to_string(), v6: i.ip().is_ipv6() })
        .collect();
    addresses.sort_by_key(|a| a.v6);

    let primary = app.primary_monitor().ok().flatten().map(|m| *m.position());
    let screens = app
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| Screen {
            width: m.size().width,
            height: m.size().height,
            scale: m.scale_factor(),
            primary: primary.map(|p| p == *m.position()).unwrap_or(false),
        })
        .collect();

    let (maker, model) = maker_model();
    let clean = |s: String| if is_filler(&s) { String::new() } else { s };
    Info {
        computer: System::host_name().unwrap_or_default(),
        user: std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default(),
        os: System::long_os_version().or_else(System::name).unwrap_or_default(),
        os_version: System::os_version().unwrap_or_default(),
        kernel: System::kernel_version().unwrap_or_default(),
        arch: System::cpu_arch(),
        maker: clean(maker),
        model: clean(model),
        cpu,
        cores: System::physical_core_count().unwrap_or(0),
        threads: cpus.len(),
        ram_total: sys.total_memory() as f64,
        ram_free: sys.available_memory() as f64,
        uptime: System::uptime(),
        disks,
        addresses,
        screens,
    }
}

/// Saves the page as a text file the person picks. Returns false when cancelled.
#[tauri::command]
async fn save_text(app: AppHandle, text: String, name: String) -> Result<bool, String> {
    if text.len() > 1024 * 1024 {
        return Err("too big".into());
    }
    let base: String = name.chars().filter(|c| c.is_alphanumeric() || "-_ .".contains(*c)).take(60).collect();
    let file = format!("{}.txt", if base.trim().is_empty() { "system-info" } else { base.trim() });
    let Some(picked) = app.dialog().file().add_filter("Text", &["txt"]).set_file_name(&file).blocking_save_file() else {
        return Ok(false);
    };
    let path = picked.into_path().map_err(|e| e.to_string())?;
    // Windows Notepad and others read UTF-8 with a BOM without guessing.
    let body = if cfg!(windows) { format!("\u{feff}{}", text.replace('\n', "\r\n")) } else { text };
    std::fs::write(path, body).map_err(|e| e.to_string())?;
    Ok(true)
}

/// The battery, on laptops (None on a desktop). Separate, because Windows takes a moment.
#[tauri::command]
async fn battery() -> Option<battery::Battery> {
    tauri::async_runtime::spawn_blocking(battery::read).await.ok().flatten()
}

mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            window::setup(app.handle(), settings::settings_path());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![window::win_ready, window::win_zoom, window::win_theme, window::report_problem, info, battery, save_text, settings::load_settings, settings::save_settings])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta System info");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, Ipv6Addr};

    #[test]
    fn addresses() {
        assert!(useful(&IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20))));
        assert!(!useful(&IpAddr::V4(Ipv4Addr::LOCALHOST)));
        assert!(!useful(&IpAddr::V4(Ipv4Addr::new(169, 254, 3, 4))));
        assert!(!useful(&IpAddr::V6("fe80::1".parse::<Ipv6Addr>().unwrap())));
        assert!(useful(&IpAddr::V6("2a02:587::1".parse::<Ipv6Addr>().unwrap())));
    }

    #[test]
    fn disks() {
        let gb = 1 << 30;
        assert!(keep_disk("/", "ext4", 200 * gb));
        assert!(keep_disk("C:\\", "NTFS", 500 * gb));
        assert!(!keep_disk("/snap/core/1", "squashfs", 2 * gb));
        assert!(!keep_disk("/boot/efi", "vfat", gb));
        assert!(!keep_disk("/x", "ext4", 1024));
    }

    #[test]
    fn filler() {
        assert!(is_filler("To Be Filled By O.E.M."));
        assert!(is_filler("System Product Name"));
        assert!(!is_filler("ThinkPad T14 Gen 3"));
    }

    #[test]
    fn real_machine_answers() {
        let (_, _) = maker_model();
        assert!(!System::cpu_arch().is_empty());
    }
}
