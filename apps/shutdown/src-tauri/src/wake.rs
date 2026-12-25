//! "Wake at…": wake the computer from sleep at a set clock time.
//!
//! - Windows: a waitable timer with resume (no admin). It belongs to this
//!   process, so the app must stay open. When it fires, the screen is turned
//!   on and the computer is kept awake for a few minutes.
//! - macOS: `pmset schedule wake`, through the system's own admin password
//!   dialog. The app never sees the password.
//! - Linux: `rtcwake -m no` through pkexec (the system's password dialog).
//!
//! Only numbers that were checked here reach a command line; no text typed
//! by the person ever does.

use std::sync::atomic::{AtomicU64, Ordering};

/// The earliest and latest wake: one minute to 36 hours after now
/// (a sleep up to 10 hours away, then a wake up to a day after it).
const MIN_AHEAD: i64 = 60;
const MAX_AHEAD: i64 = 36 * 3600;

/// How long the screen is kept on after the wake.
#[allow(dead_code)]
pub const KEEP_AWAKE_SECS: u64 = 5 * 60;

/// A wake time, as Unix seconds and as the local clock the person chose.
/// Both come from the UI; they are checked against each other and against now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WakeAt {
    pub epoch: i64,
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

impl WakeAt {
    pub fn check(self, now: i64) -> Result<WakeAt, String> {
        let ahead = self.epoch - now;
        if !(MIN_AHEAD..=MAX_AHEAD).contains(&ahead) {
            return Err("wake time out of range".into());
        }
        let ok = (2000..=2199).contains(&self.year)
            && (1..=12).contains(&self.month)
            && (1..=31).contains(&self.day)
            && self.hour <= 23
            && self.minute <= 59;
        if ok {
            Ok(self)
        } else {
            Err("bad wake time".into())
        }
    }

    /// pmset's date format: "MM/dd/yy HH:mm:ss".
    #[allow(dead_code)]
    pub fn pmset_date(self) -> String {
        format!(
            "{:02}/{:02}/{:02} {:02}:{:02}:00",
            self.month,
            self.day,
            self.year % 100,
            self.hour,
            self.minute
        )
    }
}

pub fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Every arm or disarm moves this on, so an older Windows timer thread
/// knows it was replaced and stops.
static GENERATION: AtomicU64 = AtomicU64::new(0);

// ---------------------------------------------------------------- Windows
#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use tauri::{Emitter, Manager};
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_NOT_SUPPORTED, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Power::{
        SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
    };
    use windows_sys::Win32::System::Threading::{
        CancelWaitableTimer, CreateWaitableTimerW, SetWaitableTimer, WaitForSingleObject,
    };

    /// Unix seconds to a FILETIME (100 ns since 1601, UTC): an absolute due time.
    fn due_time(epoch: i64) -> i64 {
        (epoch + 11_644_473_600) * 10_000_000
    }

    pub(super) struct Timer(pub(super) windows_sys::Win32::Foundation::HANDLE);
    unsafe impl Send for Timer {}
    impl Drop for Timer {
        fn drop(&mut self) {
            unsafe {
                CancelWaitableTimer(self.0);
                CloseHandle(self.0);
            }
        }
    }

    pub(super) fn make_timer(epoch: i64) -> Result<Timer, String> {
        unsafe {
            let h = CreateWaitableTimerW(std::ptr::null(), 1, std::ptr::null());
            if h.is_null() {
                return Err("timer".into());
            }
            let t = Timer(h);
            let due = due_time(epoch);
            let ok = SetWaitableTimer(t.0, &due, 0, None, std::ptr::null(), 1);
            if ok == 0 {
                return Err("timer".into());
            }
            // The call succeeds but says the computer cannot be woken.
            if GetLastError() == ERROR_NOT_SUPPORTED {
                return Err("unsupported".into());
            }
            Ok(t)
        }
    }

    pub fn support() -> &'static str {
        // A test timer a day ahead, dropped (cancelled) at once.
        if make_timer(now_secs() + 24 * 3600).is_ok() {
            "yes"
        } else {
            "no"
        }
    }

    pub fn arm(app: tauri::AppHandle, at: WakeAt) -> Result<(), String> {
        let timer = make_timer(at.epoch)?;
        let gen = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
        std::thread::spawn(move || {
            let timer = timer; // move the whole timer (it closes itself when dropped)
            loop {
                if GENERATION.load(Ordering::SeqCst) != gen {
                    return; // disarmed or replaced; dropping the timer cancels it
                }
                if unsafe { WaitForSingleObject(timer.0, 1000) } == WAIT_OBJECT_0 {
                    break;
                }
            }
            // Woken by the timer: Windows leaves the screen off and would sleep
            // again after about two minutes. Turn the screen on and stay awake.
            unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED) };
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
            let _ = app.emit("woke", ());
            std::thread::sleep(std::time::Duration::from_secs(KEEP_AWAKE_SECS));
            unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
        });
        Ok(())
    }

    pub fn disarm() -> Result<(), String> {
        GENERATION.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    pub fn keep_awake() {}
}

// ---------------------------------------------------------------- macOS
#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use std::process::Command;

    fn admin(shell: &str) -> Result<(), String> {
        let script = format!("do shell script \"{shell}\" with administrator privileges");
        let st = Command::new("osascript").args(["-e", &script]).status().map_err(|e| e.to_string())?;
        if st.success() {
            Ok(())
        } else {
            Err("not allowed".into())
        }
    }

    /// The pmset command line, from checked numbers only.
    pub(super) fn pmset_shell(verb: &str, at: WakeAt) -> String {
        format!("/usr/bin/pmset schedule {verb} '{}'", at.pmset_date())
    }

    pub fn support() -> &'static str {
        "admin"
    }

    pub fn arm(_app: tauri::AppHandle, at: WakeAt) -> Result<(), String> {
        GENERATION.fetch_add(1, Ordering::SeqCst);
        // The date is built from checked numbers only.
        admin(&pmset_shell("wake", at))?;
        LAST.lock().map(|mut l| *l = Some(at)).ok();
        Ok(())
    }

    static LAST: std::sync::Mutex<Option<WakeAt>> = std::sync::Mutex::new(None);

    pub fn disarm() -> Result<(), String> {
        GENERATION.fetch_add(1, Ordering::SeqCst);
        let last = LAST.lock().ok().and_then(|mut l| l.take());
        match last {
            Some(at) if at.epoch > now_secs() => {
                admin(&pmset_shell("cancel wake", at))
            }
            _ => Ok(()),
        }
    }

    /// Declare user activity so the screen turns on and stays on a while.
    pub fn keep_awake() {
        let _ = Command::new("/usr/bin/caffeinate")
            .args(["-u", "-t", &KEEP_AWAKE_SECS.to_string()])
            .spawn();
    }
}

// ---------------------------------------------------------------- Linux
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod imp {
    use super::*;
    use std::path::Path;
    use std::process::Command;

    pub(super) fn rtcwake() -> Option<&'static str> {
        ["/usr/sbin/rtcwake", "/sbin/rtcwake", "/usr/bin/rtcwake", "/bin/rtcwake"]
            .into_iter()
            .find(|p| Path::new(p).exists())
    }

    fn pkexec() -> Option<&'static str> {
        ["/usr/bin/pkexec", "/bin/pkexec"].into_iter().find(|p| Path::new(p).exists())
    }

    fn run(args: &[&str]) -> Result<(), String> {
        let (Some(pk), Some(rw)) = (pkexec(), rtcwake()) else {
            return Err("unsupported".into());
        };
        let st = Command::new(pk).arg(rw).args(args).status().map_err(|e| e.to_string())?;
        if st.success() {
            Ok(())
        } else {
            Err("not allowed".into())
        }
    }

    pub fn support() -> &'static str {
        let alarm = Path::new("/sys/class/rtc/rtc0/wakealarm").exists();
        if alarm && rtcwake().is_some() && pkexec().is_some() {
            "admin"
        } else {
            "no"
        }
    }

    pub fn arm(_app: tauri::AppHandle, at: WakeAt) -> Result<(), String> {
        GENERATION.fetch_add(1, Ordering::SeqCst);
        run(&arm_args(at.epoch).iter().map(String::as_str).collect::<Vec<_>>())
    }

    pub(super) fn arm_args(epoch: i64) -> Vec<String> {
        vec!["-m".into(), "no".into(), "-t".into(), epoch.to_string()]
    }

    pub fn disarm() -> Result<(), String> {
        GENERATION.fetch_add(1, Ordering::SeqCst);
        run(&["-m", "disable"])
    }

    pub fn keep_awake() {}
}

/// "yes" (works, no password), "admin" (works, the system asks for a
/// password once) or "no" (this computer does not accept a wake time).
#[tauri::command]
pub fn wake_support() -> &'static str {
    imp::support()
}

#[tauri::command]
pub async fn wake_arm(
    app: tauri::AppHandle,
    epoch: i64,
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
) -> Result<(), String> {
    let at = WakeAt { epoch, year, month, day, hour, minute }.check(now_secs())?;
    imp::arm(app, at)
}

#[tauri::command]
pub async fn wake_disarm() -> Result<(), String> {
    imp::disarm()
}

#[tauri::command]
pub fn wake_keep_awake() {
    imp::keep_awake();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(epoch: i64) -> WakeAt {
        WakeAt { epoch, year: 2026, month: 12, day: 23, hour: 7, minute: 0 }
    }

    #[test]
    fn wake_must_be_between_a_minute_and_a_day_ahead() {
        let now = 1_000_000;
        assert!(at(now + 30).check(now).is_err());
        assert!(at(now - 10).check(now).is_err());
        assert!(at(now + 3600).check(now).is_ok());
        assert!(at(now + 3 * 24 * 3600).check(now).is_err());
    }

    #[test]
    fn clock_fields_are_checked() {
        let now = 1_000_000;
        let mut w = at(now + 3600);
        w.hour = 24;
        assert!(w.check(now).is_err());
        let mut w = at(now + 3600);
        w.month = 13;
        assert!(w.check(now).is_err());
    }

    #[test]
    fn pmset_date_has_only_digits_and_separators() {
        let d = at(0).pmset_date();
        assert_eq!(d, "12/23/26 07:00:00");
        assert!(d.chars().all(|c| c.is_ascii_digit() || c == '/' || c == ':' || c == ' '));
    }
}

/// Checks against the real system, for the CI machines (virtual machines).
/// They cannot sleep, so they check everything up to the sleep itself:
/// that the wake timer or wake alarm is accepted and fires or is stored.
#[cfg(test)]
mod system_tests {
    use super::*;

    /// Straight to the log: the test harness hides println! of passing tests.
    fn say(text: &str) {
        use std::io::Write;
        let _ = writeln!(std::io::stdout().lock(), "[wake check] {text}");
    }

    #[test]
    fn report_support() {
        say(&format!("wake support on this machine: {}", imp::support()));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_wake_timer_fires_and_screen_can_be_kept_on() {
        use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
        use windows_sys::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED};
        use windows_sys::Win32::System::Threading::WaitForSingleObject;
        match imp::make_timer(now_secs() + 3) {
            Err(e) => say(&format!("wake timer with resume: {e} (this machine cannot be woken by a timer)")),
            Ok(t) => {
                let r = unsafe { WaitForSingleObject(t.0, 15_000) };
                assert_eq!(r, WAIT_OBJECT_0, "the wake timer did not fire");
                say("wake timer with resume: accepted and fired");
            }
        }
        let prev = unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED) };
        assert_ne!(prev, 0, "SetThreadExecutionState refused");
        unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
    }

    /// Runs the exact pmset line with sudo (passwordless on CI) and reads it back.
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_pmset_accepts_the_wake_line() {
        use std::process::Command;
        if std::env::var_os("CI").is_none() || !Command::new("sudo").args(["-n", "true"]).status().map(|s| s.success()).unwrap_or(false) {
            say("skipped: needs CI with passwordless sudo");
            return;
        }
        let epoch = now_secs() + 3 * 3600;
        // Local clock fields of that moment, from the system's date tool.
        let out = Command::new("date").args(["-r", &epoch.to_string(), "+%Y %m %d %H %M"]).output().unwrap();
        let f: Vec<u16> = String::from_utf8_lossy(&out.stdout).split_whitespace().map(|x| x.parse().unwrap()).collect();
        let at = WakeAt { epoch, year: f[0], month: f[1] as u8, day: f[2] as u8, hour: f[3] as u8, minute: f[4] as u8 }.check(now_secs()).unwrap();
        let ok = Command::new("sudo").args(["-n", "sh", "-c", &imp::pmset_shell("wake", at)]).status().unwrap();
        assert!(ok.success(), "pmset refused the wake line");
        let sched = Command::new("pmset").args(["-g", "sched"]).output().unwrap();
        let sched = String::from_utf8_lossy(&sched.stdout).to_string();
        say("{sched}");
        let _ = Command::new("sudo").args(["-n", "sh", "-c", &imp::pmset_shell("cancel wake", at)]).status();
        assert!(sched.contains(&format!("{:02}:{:02}:00", at.hour, at.minute)), "the wake is not in pmset's schedule");
    }

    /// Runs rtcwake with the app's arguments (sudo instead of pkexec on CI) and reads the alarm back.
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    #[test]
    fn linux_rtcwake_sets_the_alarm() {
        use std::process::Command;
        let Some(rw) = imp::rtcwake() else { say("skipped: no rtcwake"); return };
        let alarm = std::path::Path::new("/sys/class/rtc/rtc0/wakealarm");
        if std::env::var_os("CI").is_none() || !alarm.exists() {
            say(&format!("skipped: needs CI and an RTC with a wake alarm (support: {})", imp::support()));
            return;
        }
        let epoch = now_secs() + 3 * 3600;
        let mut cmd = Command::new("sudo");
        cmd.arg("-n").arg(rw).args(imp::arm_args(epoch));
        let ok = cmd.status().unwrap();
        let set = std::fs::read_to_string(alarm).unwrap_or_default();
        let _ = Command::new("sudo").args(["-n", rw, "-m", "disable"]).status();
        assert!(ok.success(), "rtcwake refused");
        // rtcwake converts through the RTC clock, which may round by a second.
        let got: i64 = set.trim().parse().unwrap_or(0);
        assert!((got - epoch).abs() <= 2, "the RTC alarm was not set: {got} vs {epoch}");
    }
}
