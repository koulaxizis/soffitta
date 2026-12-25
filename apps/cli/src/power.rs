//! The three power actions, the same fixed commands as the Shutdown timer app.

use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Shutdown,
    Restart,
    Sleep,
}

#[cfg(unix)]
pub fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

/// The program and arguments for an action on this OS. `root`: running as the administrator.
#[allow(unused_variables)]
pub fn command_for(action: Action, root: bool) -> (&'static str, Vec<&'static str>) {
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
        // Without a desktop session (e.g. over SSH) System Events is not there; as root the
        // system's own shutdown command works everywhere.
        match (action, root) {
            (Action::Shutdown, true) => ("/sbin/shutdown", vec!["-h", "now"]),
            (Action::Restart, true) => ("/sbin/shutdown", vec!["-r", "now"]),
            (Action::Shutdown, false) => ("/usr/bin/osascript", vec!["-e", "tell application \"System Events\" to shut down"]),
            (Action::Restart, false) => ("/usr/bin/osascript", vec!["-e", "tell application \"System Events\" to restart"]),
            (Action::Sleep, _) => ("/usr/bin/pmset", vec!["sleepnow"]),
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

/// Runs the action. Err holds the system's own words, for the message.
pub fn run(action: Action) -> Result<(), String> {
    #[cfg(unix)]
    let root = is_root();
    #[cfg(not(unix))]
    let root = false;
    let (program, args) = command_for(action, root);
    // For the release checks only (CI): say the command instead of running it.
    if std::env::var_os("SOFFITTA_DRY_RUN").is_some() {
        println!("dry run: {program} {}", args.join(" "));
        return Ok(());
    }
    let status = Command::new(program).args(&args).status().map_err(|e| format!("{program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} exited with {status}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_has_a_fixed_command() {
        for a in [Action::Shutdown, Action::Restart, Action::Sleep] {
            for root in [false, true] {
                let (program, args) = command_for(a, root);
                assert!(!program.is_empty());
                assert!(args.iter().all(|x| !x.is_empty()));
            }
        }
    }
}
