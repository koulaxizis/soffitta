//! The laptop battery, when there is one: charge now, health (how much it holds compared with
//! when it was new) and charge cycles. Each value only where the system tells it.

#[derive(serde::Serialize, Default, Debug, PartialEq)]
pub struct Battery {
    /// Charge now, 0–100.
    pub charge: Option<u32>,
    pub charging: Option<bool>,
    /// What it holds when full, as a share of what it held new, 0–100 (can be a little over 100).
    pub health: Option<u32>,
    pub cycles: Option<u32>,
}

/// full / design as a whole percent (None when either is missing or zero).
pub fn percent(full: Option<f64>, design: Option<f64>) -> Option<u32> {
    match (full, design) {
        (Some(f), Some(d)) if f > 0.0 && d > 0.0 => Some(((f / d) * 100.0).round().min(150.0) as u32),
        _ => None,
    }
}

impl Battery {
    fn some(self) -> Option<Battery> {
        (self.charge.is_some() || self.health.is_some() || self.cycles.is_some()).then_some(self)
    }
}

/// Linux: the first battery in /sys/class/power_supply (not a mouse's or a phone's).
#[cfg(all(unix, not(target_os = "macos")))]
pub fn read() -> Option<Battery> {
    let rd = std::fs::read_dir("/sys/class/power_supply").ok()?;
    for e in rd.flatten() {
        let dir = e.path();
        let get = |f: &str| std::fs::read_to_string(dir.join(f)).ok().map(|s| s.trim().to_string());
        let num = |f: &str| get(f).and_then(|s| s.parse::<f64>().ok());
        if get("type").as_deref() != Some("Battery") || get("scope").as_deref() == Some("Device") {
            continue;
        }
        let full = num("energy_full").or_else(|| num("charge_full"));
        let design = num("energy_full_design").or_else(|| num("charge_full_design"));
        let status = get("status").unwrap_or_default();
        let b = Battery {
            charge: num("capacity").map(|c| c.clamp(0.0, 100.0) as u32),
            charging: match status.as_str() {
                "Charging" | "Full" => Some(true),
                "Discharging" => Some(false),
                _ => None,
            },
            health: percent(full, design),
            cycles: num("cycle_count").filter(|c| *c > 0.0).map(|c| c as u32),
        };
        if let Some(b) = b.some() {
            return Some(b);
        }
    }
    None
}

/// The numbers macOS gives in `ioreg -rn AppleSmartBattery`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn from_ioreg(text: &str) -> Option<Battery> {
    let num = |key: &str| -> Option<f64> {
        let pat = format!("\"{key}\" = ");
        text.lines().find_map(|l| l.trim().strip_prefix(&pat)).and_then(|v| v.trim().parse::<f64>().ok())
    };
    let yes = |key: &str| -> Option<bool> {
        let pat = format!("\"{key}\" = ");
        text.lines().find_map(|l| l.trim().strip_prefix(&pat)).map(|v| v.trim() == "Yes")
    };
    let design = num("DesignCapacity");
    // Apple silicon: MaxCapacity is a percent and the mAh are in AppleRawMaxCapacity.
    let full = num("AppleRawMaxCapacity").or_else(|| num("MaxCapacity"));
    let max = num("MaxCapacity");
    let charge = match (num("CurrentCapacity"), max) {
        (Some(c), Some(m)) if m > 0.0 => Some(((c / m) * 100.0).round().clamp(0.0, 100.0) as u32),
        _ => None,
    };
    Battery {
        charge,
        charging: yes("IsCharging").map(|c| c || yes("FullyCharged") == Some(true)),
        health: percent(full, design),
        cycles: num("CycleCount").map(|c| c as u32),
    }
    .some()
}

#[cfg(target_os = "macos")]
pub fn read() -> Option<Battery> {
    let out = std::process::Command::new("/usr/sbin/ioreg").args(["-rn", "AppleSmartBattery"]).output().ok()?;
    from_ioreg(&String::from_utf8_lossy(&out.stdout))
}

/// "design;full;cycles;charge;status" from PowerShell (empty where Windows does not tell).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn from_windows(line: &str) -> Option<Battery> {
    let v: Vec<Option<f64>> = line.trim().split(';').map(|s| s.trim().parse::<f64>().ok()).collect();
    let at = |i: usize| v.get(i).copied().flatten();
    // No battery at all: Win32_Battery has no charge.
    at(3)?;
    Battery {
        charge: at(3).map(|c| c.clamp(0.0, 100.0) as u32),
        // BatteryStatus 2 = on mains; 6–9 = charging
        charging: at(4).map(|s| matches!(s as u32, 2 | 6..=9)),
        health: percent(at(1), at(0)),
        cycles: at(2).filter(|c| *c > 0.0).map(|c| c as u32),
    }
    .some()
}

#[cfg(windows)]
pub fn read() -> Option<Battery> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = "$ErrorActionPreference='SilentlyContinue';\
        $s=(Get-CimInstance -Namespace root/wmi -ClassName BatteryStaticData|Select-Object -First 1).DesignedCapacity;\
        $f=(Get-CimInstance -Namespace root/wmi -ClassName BatteryFullChargedCapacity|Select-Object -First 1).FullChargedCapacity;\
        $c=(Get-CimInstance -Namespace root/wmi -ClassName BatteryCycleCount|Select-Object -First 1).CycleCount;\
        $w=Get-CimInstance Win32_Battery|Select-Object -First 1;\
        \"$s;$f;$c;$($w.EstimatedChargeRemaining);$($w.BatteryStatus)\"";
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    from_windows(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_is_full_over_design() {
        assert_eq!(percent(Some(45.0), Some(50.0)), Some(90));
        assert_eq!(percent(None, Some(50.0)), None);
        assert_eq!(percent(Some(45.0), Some(0.0)), None);
    }

    #[test]
    fn reads_macos() {
        let text = r#"
      "MaxCapacity" = 100
      "CurrentCapacity" = 76
      "CycleCount" = 312
      "DesignCapacity" = 4563
      "AppleRawMaxCapacity" = 4105
      "IsCharging" = No
      "FullyCharged" = No
"#;
        assert_eq!(from_ioreg(text), Some(Battery { charge: Some(76), charging: Some(false), health: Some(90), cycles: Some(312) }));
        assert_eq!(from_ioreg("nothing here"), None);
    }

    #[test]
    fn reads_windows() {
        assert_eq!(
            from_windows("57000;51300;214;83;2\r\n"),
            Some(Battery { charge: Some(83), charging: Some(true), health: Some(90), cycles: Some(214) })
        );
        assert_eq!(from_windows(";;;;\r\n"), None);
        assert_eq!(from_windows(";;;64;1").unwrap().health, None);
    }

    #[test]
    fn reading_never_panics() {
        let _ = read();
    }
}
