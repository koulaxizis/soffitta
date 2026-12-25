//! How long since the last keyboard or mouse input, where the system can tell. None without a
//! desktop (a server, SSH): then all the time counts as time in use.

#[cfg(windows)]
pub struct Probe;

#[cfg(windows)]
impl Probe {
    pub fn new() -> Self {
        Probe
    }
    pub fn idle_ms(&self) -> Option<u64> {
        use windows_sys::Win32::System::SystemInformation::GetTickCount;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
        let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if unsafe { GetLastInputInfo(&mut info) } == 0 {
            return None;
        }
        Some(unsafe { GetTickCount() }.wrapping_sub(info.dwTime) as u64)
    }
}

#[cfg(target_os = "macos")]
pub struct Probe;

#[cfg(target_os = "macos")]
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(state: i32, event: u32) -> f64;
}

#[cfg(target_os = "macos")]
impl Probe {
    pub fn new() -> Self {
        Probe
    }
    pub fn idle_ms(&self) -> Option<u64> {
        // kCGEventSourceStateCombinedSessionState = 0, kCGAnyInputEventType = !0.
        let s = unsafe { CGEventSourceSecondsSinceLastEventType(0, !0) };
        (0.0..1.0e9).contains(&s).then_some((s * 1000.0) as u64)
    }
}

/// GNOME (Mutter) and KDE / others (org.freedesktop.ScreenSaver) tell the idle time over D-Bus.
#[cfg(all(unix, not(target_os = "macos")))]
pub struct Probe(Option<zbus::blocking::Connection>);

#[cfg(all(unix, not(target_os = "macos")))]
impl Probe {
    pub fn new() -> Self {
        // No desktop session: no session bus, nothing to ask.
        let desktop = std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some()
            || std::env::var_os("WAYLAND_DISPLAY").is_some()
            || std::env::var_os("DISPLAY").is_some();
        Probe(if desktop { zbus::blocking::Connection::session().ok() } else { None })
    }
    pub fn idle_ms(&self) -> Option<u64> {
        let conn = self.0.as_ref()?;
        if let Some(ms) = conn
            .call_method(
                Some("org.gnome.Mutter.IdleMonitor"),
                "/org/gnome/Mutter/IdleMonitor/Core",
                Some("org.gnome.Mutter.IdleMonitor"),
                "GetIdletime",
                &(),
            )
            .ok()
            .and_then(|m| m.body().deserialize::<u64>().ok())
        {
            return Some(ms);
        }
        conn.call_method(
            Some("org.freedesktop.ScreenSaver"),
            "/org/freedesktop/ScreenSaver",
            Some("org.freedesktop.ScreenSaver"),
            "GetSessionIdleTime",
            &(),
        )
        .ok()
        .and_then(|m| m.body().deserialize::<u32>().ok())
        .map(u64::from)
    }
}
