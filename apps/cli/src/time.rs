//! Lengths such as 45m or 1h30m, clock times such as 23:00, and how they are printed.

/// "45m", "2h", "1h30m", "90s", "1h 30m" or a plain number of minutes ("45"), in seconds.
pub fn parse_duration(s: &str) -> Option<u64> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
    if s.is_empty() {
        return None;
    }
    if s.bytes().all(|b| b.is_ascii_digit()) {
        return s.parse::<u64>().ok()?.checked_mul(60);
    }
    let mut total: u64 = 0;
    let mut num = String::new();
    let mut seen = 0u8; // h, m, s must come in this order, each once
    for c in s.chars() {
        if c.is_ascii_digit() {
            num.push(c);
            continue;
        }
        let (mul, rank) = match c {
            'h' => (3600, 1),
            'm' => (60, 2),
            's' => (1, 3),
            _ => return None,
        };
        if num.is_empty() || rank <= seen {
            return None;
        }
        seen = rank;
        total = total.checked_add(num.parse::<u64>().ok()?.checked_mul(mul)?)?;
        num.clear();
    }
    if !num.is_empty() {
        return None;
    }
    Some(total)
}

/// "23:00" or "7:05" as (hour, minute).
pub fn parse_clock(s: &str) -> Option<(u32, u32)> {
    let (h, m) = s.trim().split_once(':')?;
    if h.is_empty() || h.len() > 2 || m.len() != 2 || !h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (h, m) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some((h, m))
}

/// Seconds from `now` (seconds since local midnight) to the next hour:minute; a time already
/// passed today means tomorrow. Never 0: "at 23:00" said at 23:00:00 means tomorrow.
pub fn seconds_until(now: u32, hour: u32, minute: u32) -> u64 {
    let target = hour * 3600 + minute * 60;
    let d = (target + 86_400 - now % 86_400) % 86_400;
    if d == 0 {
        86_400
    } else {
        d as u64
    }
}

/// Seconds since local midnight, now.
pub fn local_now() -> u32 {
    #[cfg(unix)]
    {
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        let t = unsafe { libc::time(std::ptr::null_mut()) };
        if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
            return 0;
        }
        (tm.tm_hour * 3600 + tm.tm_min * 60 + tm.tm_sec) as u32
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::GetLocalTime;
        let mut st = unsafe { std::mem::zeroed() };
        unsafe { GetLocalTime(&mut st) };
        st.wHour as u32 * 3600 + st.wMinute as u32 * 60 + st.wSecond as u32
    }
}

/// The local clock time `secs` from now, as "22:45".
pub fn clock_in(secs: u64) -> String {
    let t = (local_now() as u64 + secs) % 86_400;
    format!("{:02}:{:02}", t / 3600, t % 3600 / 60)
}

/// Time left as "4:59", "44:59" or "1:59:59".
pub fn left(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, secs % 3600 / 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// A length for people: "45 min", "1 h 40 min" (Greek: "45 λεπ.", "1 ώ 40 λεπ.").
pub fn human(secs: u64, greek: bool) -> String {
    let (h_unit, m_unit, s_unit) = if greek { ("ώ", "λεπ.", "δευτ.") } else { ("h", "min", "s") };
    if secs < 60 {
        return format!("{secs} {s_unit}");
    }
    let mins = (secs + 30) / 60;
    let (h, m) = (mins / 60, mins % 60);
    match (h, m) {
        (0, m) => format!("{m} {m_unit}"),
        (h, 0) => format!("{h} {h_unit}"),
        (h, m) => format!("{h} {h_unit} {m} {m_unit}"),
    }
}

/// Seconds since 1970 by the wall clock, so a countdown stays right after the computer slept.
pub fn wall() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// Waits `secs`, calling `each` with the whole seconds left about once a second.
/// Returns false when Ctrl+C stopped it.
pub fn wait(secs: u64, mut each: impl FnMut(u64)) -> bool {
    let end = wall() + secs as f64;
    let mut last = u64::MAX;
    loop {
        if crate::cancelled() {
            return false;
        }
        let left = end - wall();
        if left <= 0.0 {
            return true;
        }
        let whole = left.ceil() as u64;
        if whole != last {
            last = whole;
            each(whole);
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations() {
        assert_eq!(parse_duration("45m"), Some(2700));
        assert_eq!(parse_duration("45"), Some(2700));
        assert_eq!(parse_duration("2h"), Some(7200));
        assert_eq!(parse_duration("1h30m"), Some(5400));
        assert_eq!(parse_duration("1h 30m"), Some(5400));
        assert_eq!(parse_duration("90s"), Some(90));
        assert_eq!(parse_duration("1H5M10S"), Some(3910));
        for bad in ["", "m", "30x", "30m1h", "1h1h", "-5m", "1.5h", "5m3", "99999999999999999999h"] {
            assert_eq!(parse_duration(bad), None, "{bad}");
        }
    }

    #[test]
    fn clock_times() {
        assert_eq!(parse_clock("23:00"), Some((23, 0)));
        assert_eq!(parse_clock("7:05"), Some((7, 5)));
        for bad in ["24:00", "12:60", "12", "12:5", ":30", "123:00", "ab:cd"] {
            assert_eq!(parse_clock(bad), None, "{bad}");
        }
    }

    #[test]
    fn until_a_clock_time() {
        assert_eq!(seconds_until(22 * 3600, 23, 0), 3600);
        // Already passed today: tomorrow.
        assert_eq!(seconds_until(23 * 3600 + 1, 23, 0), 86_399);
        assert_eq!(seconds_until(23 * 3600, 23, 0), 86_400);
        assert_eq!(seconds_until(23 * 3600 + 59 * 60, 0, 30), 31 * 60);
    }

    #[test]
    fn printing() {
        assert_eq!(left(299), "04:59");
        assert_eq!(left(2699), "44:59");
        assert_eq!(left(7199), "1:59:59");
        assert_eq!(human(6000, false), "1 h 40 min");
        assert_eq!(human(2700, false), "45 min");
        assert_eq!(human(7200, true), "2 ώ");
        assert_eq!(human(20, false), "20 s");
    }
}
