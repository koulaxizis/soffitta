//! Soffitta Shutdown timer: the timer lives in the UI; this side only runs
//! one of three fixed power actions. No user text ever reaches a shell.

use std::process::Command;
use tauri::Manager;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    Shutdown,
    Restart,
    Sleep,
}

impl Action {
    fn parse(s: &str) -> Option<Action> {
        match s {
            "shutdown" => Some(Action::Shutdown),
            "restart" => Some(Action::Restart),
            "sleep" => Some(Action::Sleep),
            _ => None,
        }
    }
}

/// The program and arguments for an action on this OS.
fn command_for(action: Action) -> (&'static str, Vec<&'static str>) {
    #[cfg(target_os = "windows")]
    {
        match action {
            Action::Shutdown => ("shutdown", vec!["/s", "/t", "0"]),
            Action::Restart => ("shutdown", vec!["/r", "/t", "0"]),
            // SetSuspendState('Suspend') sleeps even when hibernation is enabled.
            Action::Sleep => (
                "powershell",
                vec![
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Application]::SetSuspendState('Suspend', $false, $false)",
                ],
            ),
        }
    }
    #[cfg(target_os = "macos")]
    {
        match action {
            Action::Shutdown => ("osascript", vec!["-e", "tell application \"System Events\" to shut down"]),
            Action::Restart => ("osascript", vec!["-e", "tell application \"System Events\" to restart"]),
            Action::Sleep => ("pmset", vec!["sleepnow"]),
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        match action {
            Action::Shutdown => ("systemctl", vec!["poweroff"]),
            Action::Restart => ("systemctl", vec!["reboot"]),
            Action::Sleep => ("systemctl", vec!["suspend"]),
        }
    }
}

#[tauri::command]
fn power(action: String) -> Result<(), String> {
    let action = Action::parse(&action).ok_or_else(|| "unknown action".to_string())?;
    let (program, args) = command_for(action);
    let mut cmd = Command::new(program);
    cmd.args(&args);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let status = cmd.status().map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} exited with {status}"))
    }
}

/// Portable: settings live in a small JSON file next to the app
/// (next to the .exe, the .AppImage or the .app bundle), so the app can be
/// carried on a USB stick or used on a shared computer.
const SETTINGS_FILE: &str = "soffitta-shutdown.json";
const SETTINGS_MAX: usize = 4096;

fn portable_dir() -> Option<std::path::PathBuf> {
    if let Some(appimage) = std::env::var_os("APPIMAGE") {
        return std::path::Path::new(&appimage).parent().map(|p| p.to_path_buf());
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.to_path_buf();
    // Inside X.app/Contents/MacOS: use the folder that holds X.app.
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
    let path = portable_dir()?.join(SETTINGS_FILE);
    let text = std::fs::read_to_string(path).ok()?;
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

/// One minute before the action: show the window so the person can cancel.
#[tauri::command]
fn bring_to_front(app: tauri::AppHandle) -> Result<(), String> {
    let w = app.get_webview_window("main").ok_or("no window")?;
    let _ = w.unminimize();
    let _ = w.show();
    let _ = w.set_focus();
    let _ = w.set_always_on_top(true);
    let _ = w.request_user_attention(Some(tauri::UserAttentionType::Critical));
    Ok(())
}

/// After a cancel or +5 minutes the window is an ordinary window again.
#[tauri::command]
fn release_front(app: tauri::AppHandle) -> Result<(), String> {
    let w = app.get_webview_window("main").ok_or("no window")?;
    let _ = w.set_always_on_top(false);
    Ok(())
}

mod chain;
mod wake;
mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            window::setup(app.handle(), settings_path());
            chain::setup(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![window::win_ready, window::win_zoom, window::win_theme, window::report_problem, power, wake::wake_support, wake::wake_arm, wake::wake_disarm, wake::wake_keep_awake, bring_to_front, release_front, load_settings, save_settings, chain::chain_step, chain::chain_done])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Shutdown");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_three_actions_are_accepted() {
        assert_eq!(Action::parse("shutdown"), Some(Action::Shutdown));
        assert_eq!(Action::parse("restart"), Some(Action::Restart));
        assert_eq!(Action::parse("sleep"), Some(Action::Sleep));
        assert_eq!(Action::parse("rm -rf /"), None);
        assert_eq!(Action::parse(""), None);
    }

    #[test]
    fn every_action_has_a_command() {
        for a in [Action::Shutdown, Action::Restart, Action::Sleep] {
            let (program, _) = command_for(a);
            assert!(!program.is_empty());
        }
    }
}
