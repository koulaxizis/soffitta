//! Keeping the computer (and the screen) awake, as the Keep awake app does. Every hold ends
//! with this program, so a crash or a closed terminal never leaves the computer unable to sleep.
//! The power settings are never changed.

#[cfg(all(unix, not(target_os = "macos")))]
const WHO: &str = "Soffitta Keep awake";
#[cfg(all(unix, not(target_os = "macos")))]
const WHY: &str = "soffitta awake is running";

/// Held while this value lives (and in any case until the program ends).
pub struct Hold {
    /// The screen part could not be held here (e.g. no desktop, or some Wayland desktops).
    pub screen_held: bool,
    #[cfg(target_os = "macos")]
    _child: std::process::Child,
    #[cfg(all(unix, not(target_os = "macos")))]
    _fd: Option<zbus::zvariant::OwnedFd>,
    #[cfg(all(unix, not(target_os = "macos")))]
    _screen: Option<zbus::blocking::Connection>,
}

#[cfg(windows)]
pub fn hold(screen: bool) -> Result<Hold, String> {
    use windows_sys::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED};
    // The state belongs to this (the main) thread and lasts until the program ends.
    let mut flags = ES_CONTINUOUS | ES_SYSTEM_REQUIRED;
    if screen {
        flags |= ES_DISPLAY_REQUIRED;
    }
    if unsafe { SetThreadExecutionState(flags) } == 0 {
        return Err("SetThreadExecutionState failed".into());
    }
    Ok(Hold { screen_held: screen })
}

#[cfg(target_os = "macos")]
pub fn hold(screen: bool) -> Result<Hold, String> {
    // -w: caffeinate ends by itself when this program ends.
    let pid = std::process::id().to_string();
    let mut args = vec!["-i"];
    if screen {
        args.push("-d");
    }
    args.extend(["-w", pid.as_str()]);
    let child = std::process::Command::new("/usr/bin/caffeinate")
        .args(&args)
        .stdin(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("caffeinate: {e}"))?;
    Ok(Hold { screen_held: screen, _child: child })
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn hold(screen: bool) -> Result<Hold, String> {
    // logind (works without a desktop too): released when this file descriptor closes.
    let what = if screen { "idle:sleep" } else { "sleep" };
    let logind = (|| -> Result<zbus::zvariant::OwnedFd, String> {
        let sys = zbus::blocking::Connection::system().map_err(|e| format!("system bus: {e}"))?;
        let reply = sys
            .call_method(
                Some("org.freedesktop.login1"),
                "/org/freedesktop/login1",
                Some("org.freedesktop.login1.Manager"),
                "Inhibit",
                &(what, WHO, WHY, "block"),
            )
            .map_err(|e| format!("logind: {e}"))?;
        reply.body().deserialize::<zbus::zvariant::OwnedFd>().map_err(|e| format!("logind: {e}"))
    })();
    let (fd, why_not) = match logind {
        Ok(fd) => (Some(fd), String::new()),
        Err(e) => (None, e),
    };
    // The desktop's screen saver: released when this connection closes.
    let screen_conn = if screen {
        zbus::blocking::Connection::session().ok().and_then(|conn| {
            conn.call_method(
                Some("org.freedesktop.ScreenSaver"),
                "/org/freedesktop/ScreenSaver",
                Some("org.freedesktop.ScreenSaver"),
                "Inhibit",
                &(WHO, WHY),
            )
            .ok()?
            .body()
            .deserialize::<u32>()
            .ok()?;
            Some(conn)
        })
    } else {
        None
    };
    if fd.is_none() && screen_conn.is_none() {
        if why_not.contains("InteractiveAuthorizationRequired") || why_not.contains("AccessDenied") {
            // No login session (a cron job, a service): only the administrator may.
            return Err(format!(
                "{} sudo ({why_not})",
                crate::text::tr("this needs admin rights here. Try again with", "εδώ χρειάζονται δικαιώματα διαχειριστή. Δοκίμασε ξανά με")
            ));
        }
        return Err(format!("systemd-logind did not allow it ({why_not})"));
    }
    Ok(Hold { screen_held: !screen || screen_conn.is_some(), _fd: fd, _screen: screen_conn })
}
