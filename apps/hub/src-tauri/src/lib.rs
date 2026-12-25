//! Soffitta Hub: lists the Soffitta tools from catalog.json, downloads their portable files from
//! GitHub Releases into a tools folder next to the Hub, checks each with SHA-256, updates, opens
//! and removes them. The engine is in core.rs; this file hands it to the page in ui/.
//!
//! Commands: get_settings, save_settings, state, fetch_catalog, cached_catalog, install, remove,
//! launch, open_folder, pick_folder, shortcut, self_update, restart; chains (chains.rs):
//! get_chains, save_chains, run_step, stop_step.

mod chains;
mod core;

use crate::core::Res;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

/// Portable: the Hub's settings live next to it, and the tools go in a folder beside it.
const SETTINGS_FILE: &str = "soffitta-hub.json";
const TOOLS_FOLDER: &str = "Soffitta tools";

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

/// The Hub's own file, the one an update replaces: the .exe, the .AppImage or the .app.
fn own_file() -> Option<PathBuf> {
    if cfg!(debug_assertions) {
        return None;
    }
    if let Some(appimage) = std::env::var_os("APPIMAGE") {
        return Some(PathBuf::from(appimage));
    }
    let exe = std::env::current_exe().ok()?;
    match core::os() {
        "windows" => Some(exe),
        "macos" => {
            let app = exe.parent()?.parent()?.parent()?.to_path_buf();
            app.extension().map(|e| e == "app").unwrap_or(false).then_some(app)
        }
        _ => None, // Linux outside an AppImage (a development run)
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Settings {
    #[serde(default)]
    lang: Option<String>,
    #[serde(default)]
    tools_dir: Option<String>,
    #[serde(default = "yes")]
    check_on_start: bool,
    #[serde(default)]
    shortcuts: bool,
    #[serde(default)]
    chains: Vec<chains::Chain>,
    /// "light" or "dark" chosen with the theme button; None follows the system.
    #[serde(default)]
    theme: Option<String>,
}

fn yes() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings { lang: None, tools_dir: None, check_on_start: true, shortcuts: false, chains: Vec::new(), theme: None }
    }
}

fn read_settings() -> Settings {
    portable_dir()
        .and_then(|d| fs::read_to_string(d.join(SETTINGS_FILE)).ok())
        .filter(|t| t.len() < 256 * 1024)
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn write_settings(s: &Settings) -> Res<()> {
    let path = portable_dir().ok_or("no folder")?.join(SETTINGS_FILE);
    fs::write(path, serde_json::to_string_pretty(s).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn tools_dir() -> Res<PathBuf> {
    let s = read_settings();
    let dir = match s.tools_dir {
        Some(d) if Path::new(&d).is_absolute() => PathBuf::from(d),
        _ => portable_dir().ok_or("no folder")?.join(TOOLS_FOLDER),
    };
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

#[tauri::command]
fn get_settings() -> Settings {
    read_settings()
}

#[tauri::command]
fn save_settings(lang: Option<String>, check_on_start: bool, shortcuts: bool) -> Res<()> {
    let mut s = read_settings();
    s.lang = lang.filter(|l| l == "el" || l == "en");
    s.check_on_start = check_on_start;
    s.shortcuts = shortcuts;
    write_settings(&s)
}

/// "light" and "dark" set the window's theme; anything else follows the system.
fn wanted_theme(theme: Option<&str>) -> Option<tauri::Theme> {
    match theme {
        Some("light") => Some(tauri::Theme::Light),
        Some("dark") => Some(tauri::Theme::Dark),
        _ => None,
    }
}

/// The theme button: "auto" (the system's), "light" or "dark", set at once and kept.
#[tauri::command]
fn set_theme(window: tauri::WebviewWindow, theme: String) -> Res<String> {
    let wanted = wanted_theme(Some(&theme));
    let _ = window.set_theme(wanted);
    let mut s = read_settings();
    s.theme = wanted.map(|_| theme.clone());
    write_settings(&s)?;
    Ok(if wanted.is_some() { theme } else { "auto".into() })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Installed {
    /// None: the file is there but not put there by this Hub (version unknown).
    version: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct State {
    os: &'static str,
    hub_version: String,
    can_self_update: bool,
    tools_dir: String,
    installed: std::collections::BTreeMap<String, Installed>,
}

/// What is installed, for the tools the page knows: [(id, label)], label as in the file names.
#[tauri::command]
fn state(app: tauri::AppHandle, tools: Vec<(String, String)>) -> Res<State> {
    let dir = tools_dir()?;
    let os = core::os();
    let mut records = core::read_records(&dir);
    let before = records.len();
    records.retain(|_, r| core::present(&dir, r));
    if records.len() != before {
        let _ = core::write_records(&dir, &records);
    }
    let mut installed = std::collections::BTreeMap::new();
    for (id, label) in tools {
        if !core::valid_id(&id) {
            continue;
        }
        if let Some(r) = records.get(&id) {
            installed.insert(id, Installed { version: Some(r.version.clone()) });
        } else if label.bytes().all(|b| b.is_ascii_alphanumeric()) && !label.is_empty()
            && dir.join(core::installed_name(&label, os)).exists()
        {
            installed.insert(id, Installed { version: None });
        }
    }
    Ok(State {
        os,
        hub_version: app.package_info().version.to_string(),
        can_self_update: own_file().is_some(),
        tools_dir: dir.to_string_lossy().to_string(),
        installed,
    })
}

#[tauri::command]
async fn fetch_catalog() -> Res<String> {
    let text = tauri::async_runtime::spawn_blocking(core::fetch_catalog).await.map_err(|e| e.to_string())??;
    if let Ok(dir) = tools_dir() {
        let _ = fs::write(dir.join(core::CATALOG_CACHE), &text);
    }
    Ok(text)
}

/// The last catalog seen, so the list works offline.
#[tauri::command]
fn cached_catalog() -> Option<String> {
    let text = fs::read_to_string(tools_dir().ok()?.join(core::CATALOG_CACHE)).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?;
    Some(text)
}

#[derive(Serialize, Clone)]
struct Progress {
    id: String,
    done: u64,
    total: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileEntry {
    name: String,
    size: u64,
    sha256: String,
}

/// Checks a catalog file entry and returns (url, label).
fn checked(id: &str, version: &str, f: &FileEntry) -> Res<(String, String)> {
    if !core::valid_id(id) || !core::valid_version(version) || !core::valid_sha(&f.sha256) {
        return Err("bad catalog entry".into());
    }
    let label = core::label_of(&f.name, version, core::os()).ok_or("bad catalog entry")?;
    Ok((format!("{}/{id}-v{version}/{}", core::releases_base(), f.name), label))
}

/// Downloads a tool (new or newer), checks it, puts it in the tools folder and records it.
#[tauri::command]
async fn install(app: tauri::AppHandle, id: String, version: String, file: FileEntry, title: String) -> Res<String> {
    let (url, label) = checked(&id, &version, &file)?;
    if id == "hub" {
        return Err("bad catalog entry".into());
    }
    let dir = tools_dir()?;
    let shortcuts = read_settings().shortcuts;
    tauri::async_runtime::spawn_blocking(move || -> Res<String> {
        let os = core::os();
        let target_name = core::installed_name(&label, os);
        let part = dir.join(format!("Soffitta-{label}.part"));
        let pid = id.clone();
        core::download(&url, file.size, &file.sha256, &part, |done, total| {
            let _ = app.emit("hub-progress", Progress { id: pid.clone(), done, total });
        })?;
        let target = dir.join(&target_name);
        core::put_in_place(&part, &target, os)?;
        let mut records = core::read_records(&dir);
        let mut shortcut = records.get(&id).and_then(|r| r.shortcut.clone());
        if shortcuts && shortcut.is_none() {
            let name = core::shortcut_name(&title);
            if core::make_shortcut(&target, &name, &id).is_ok() {
                shortcut = Some(name);
            }
        }
        records.insert(id, core::Record { version: version.clone(), file: target_name, shortcut });
        core::write_records(&dir, &records)?;
        Ok(version)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Removes a tool's file and its desktop shortcut. Its settings file stays.
#[tauri::command]
fn remove(id: String, label: String) -> Res<()> {
    let dir = tools_dir()?;
    let mut records = core::read_records(&dir);
    let file = match records.get(&id) {
        Some(r) => r.file.clone(),
        None if label.bytes().all(|b| b.is_ascii_alphanumeric()) && !label.is_empty() => {
            core::installed_name(&label, core::os())
        }
        None => return Err("not installed".into()),
    };
    core::remove_installed(&dir, &file)?;
    if let Some(r) = records.remove(&id) {
        if let Some(name) = r.shortcut {
            core::remove_shortcut(&name, &id);
        }
        core::write_records(&dir, &records)?;
    }
    Ok(())
}

fn installed_path(id: &str, label: &str) -> Res<PathBuf> {
    let dir = tools_dir()?;
    let file = match core::read_records(&dir).get(id) {
        Some(r) => r.file.clone(),
        None => core::installed_name(label, core::os()),
    };
    if file.contains(['/', '\\']) || !label.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("bad name".into());
    }
    let p = dir.join(file);
    p.exists().then_some(p).ok_or_else(|| "not installed".into())
}

#[tauri::command]
fn launch(id: String, label: String) -> Res<()> {
    core::launch(&installed_path(&id, &label)?)
}

#[tauri::command]
fn open_folder() -> Res<()> {
    core::open_folder(&tools_dir()?)
}

/// Picks another tools folder. Tools already downloaded stay where they are.
#[tauri::command]
async fn pick_folder(app: tauri::AppHandle) -> Res<Option<String>> {
    let Some(picked) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    let path = picked.into_path().map_err(|e| e.to_string())?;
    let mut s = read_settings();
    s.tools_dir = Some(path.to_string_lossy().to_string());
    write_settings(&s)?;
    Ok(Some(tools_dir()?.to_string_lossy().to_string()))
}

/// Turns the desktop shortcut of one installed tool on or off.
#[tauri::command]
fn shortcut(id: String, label: String, title: String, on: bool) -> Res<()> {
    let dir = tools_dir()?;
    let mut records = core::read_records(&dir);
    let Some(rec) = records.get_mut(&id) else { return Ok(()) };
    if on && rec.shortcut.is_none() {
        let name = core::shortcut_name(&title);
        core::make_shortcut(&installed_path(&id, &label)?, &name, &id)?;
        rec.shortcut = Some(name);
    } else if !on {
        if let Some(name) = rec.shortcut.take() {
            core::remove_shortcut(&name, &id);
        }
    }
    core::write_records(&dir, &records)
}

/// Downloads the Hub's newer version and puts it in place of this one. The page then restarts.
#[tauri::command]
async fn self_update(app: tauri::AppHandle, version: String, file: FileEntry) -> Res<()> {
    let (url, label) = checked("hub", &version, &file)?;
    if label != "Hub" {
        return Err("bad catalog entry".into());
    }
    let target = own_file().ok_or("not portable")?;
    tauri::async_runtime::spawn_blocking(move || -> Res<()> {
        let part = target.with_file_name("Soffitta-Hub.part");
        core::download(&url, file.size, &file.sha256, &part, |done, total| {
            let _ = app.emit("hub-progress", Progress { id: "hub".into(), done, total });
        })?;
        core::put_in_place(&part, &target, core::os())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The saved chains, each checked again (a hand-edited file cannot slip anything through).
#[tauri::command]
fn get_chains() -> Vec<chains::Chain> {
    read_settings().chains.iter().filter_map(|c| chains::check_chain(c).ok()).take(chains::MAX_CHAINS).collect()
}

#[tauri::command]
fn save_chains(list: Vec<chains::Chain>) -> Res<Vec<chains::Chain>> {
    let list = chains::check_chains(&list)?;
    let mut s = read_settings();
    s.chains = list.clone();
    write_settings(&s)?;
    Ok(list)
}

/// Runs one tool step of a chain and waits for the tool to close.
#[tauri::command]
async fn run_step(id: String, label: String, name: String, lang: String, step: chains::Step) -> Res<chains::Outcome> {
    if id != step.tool || id == "wait" {
        return Err("bad step".into());
    }
    let exe = installed_path(&id, &label)?;
    let dir = tools_dir()?;
    tauri::async_runtime::spawn_blocking(move || chains::run_tool(&dir, &exe, &name, &lang, &step))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn stop_step() {
    chains::stop();
}

#[tauri::command]
fn restart(app: tauri::AppHandle) -> Res<()> {
    let me = own_file().ok_or("not portable")?;
    core::launch(&me)?;
    app.exit(0);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let (Some(t), Some(w)) = (wanted_theme(read_settings().theme.as_deref()), app.get_webview_window("main")) {
                let _ = w.set_theme(Some(t));
            }
            if let Ok(dir) = tools_dir() {
                core::clean_leftovers(&dir);
            }
            if let Some(dir) = portable_dir() {
                core::clean_leftovers(&dir);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            set_theme,
            state,
            fetch_catalog,
            cached_catalog,
            install,
            remove,
            launch,
            open_folder,
            pick_folder,
            shortcut,
            self_update,
            restart,
            get_chains,
            save_chains,
            run_step,
            stop_step
        ])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Hub");
}
