//! soffitta breaks [--eyes 20m | --eyes off] [--stand 60m | --stand off]
//!
//! Reminds you to rest your eyes (20-20-20) and to stand up. As in breaks-core.js (shared by
//! the Break reminder app and orOS), only time in use counts: a minute away rests the eyes,
//! five minutes away count as standing up. Without a desktop the system cannot tell, so all
//! the time counts. A reminder is a line and the terminal's bell; then the count starts again.

use crate::text::{greek, tr};
use crate::{no_more, out, take_value, time, Args, Fail, EXIT_CANCELLED, EXIT_OK};

/// Input in the last minute = in use.
const ACTIVE_MS: u64 = 60_000;
/// Away this long: the eyes rested.
const EYES_REST: f64 = 60.0;
/// Away this long: a stand-up break.
const STAND_REST: f64 = 300.0;
const SAMPLE_EVERY: f64 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// Seconds of use between reminders, None = off.
    pub eyes: Option<u64>,
    pub stand: Option<u64>,
}

/// Seconds of use since the last eyes / stand break, and the last moment in use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub e: f64,
    pub s: f64,
    pub at: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Due {
    Eyes,
    Stand,
}

impl State {
    /// A moment `now` in use or not (breaks-core step()).
    pub fn step(&mut self, now: f64, active: bool) {
        if !active {
            return;
        }
        let gap = if self.at > 0.0 { now - self.at } else { 0.0 };
        if gap >= STAND_REST {
            self.e = 0.0;
            self.s = 0.0;
        } else if gap >= EYES_REST {
            self.e = 0.0;
        } else if gap > 0.0 {
            self.e += gap;
            self.s += gap;
        }
        self.at = now;
    }
    /// What is due now; standing up comes first (it rests the eyes too).
    pub fn due(&self, o: &Options) -> Option<Due> {
        if o.stand.is_some_and(|x| self.s >= x as f64) {
            return Some(Due::Stand);
        }
        if o.eyes.is_some_and(|x| self.e >= x as f64) {
            return Some(Due::Eyes);
        }
        None
    }
    /// The reminder was shown: its count starts again.
    pub fn done(&mut self, d: Due) {
        self.e = 0.0;
        if d == Due::Stand {
            self.s = 0.0;
        }
    }
}

fn every(rest: &mut Vec<String>, name: &str, default: u64, min_m: u64, max_m: u64) -> Result<Option<u64>, String> {
    match take_value(rest, name)? {
        None => Ok(Some(default)),
        Some(w) if w.eq_ignore_ascii_case("off") => Ok(None),
        Some(w) => {
            let s = time::parse_duration(&w).ok_or_else(|| format!("{name}: {} \"{w}\"", tr("not a length of time:", "δεν είναι διάρκεια:")))?;
            if s < min_m * 60 || s > max_m * 60 {
                return Err(format!("{name}: {} {min_m}–{max_m} {}, {} off", tr("between", "από"), tr("minutes", "λεπτά"), tr("or", "ή")));
            }
            Ok(Some(s))
        }
    }
}

pub fn options(rest: &mut Vec<String>) -> Result<Options, String> {
    let eyes = every(rest, "--eyes", 20 * 60, 5, 120)?;
    let stand = every(rest, "--stand", 60 * 60, 10, 180)?;
    no_more(rest)?;
    if eyes.is_none() && stand.is_none() {
        return Err(tr("both reminders are off: nothing to do", "και οι δύο υπενθυμίσεις είναι κλειστές: δεν έχω τι να κάνω").into());
    }
    Ok(Options { eyes, stand })
}

fn help() -> &'static str {
    tr(
        "soffitta breaks [--eyes 20m | --eyes off] [--stand 60m | --stand off]

  Reminds you to look about 6 metres away for 20 seconds every 20 minutes, and to stand up
  every 60 minutes, with a line and the terminal's bell. Only time at the computer counts
  where the system can tell (a desktop); without one, all the time counts. Ctrl+C stops.",
        "soffitta breaks [--eyes 20m | --eyes off] [--stand 60m | --stand off]

  Σου θυμίζει να κοιτάξεις περίπου 6 μέτρα μακριά για 20 δευτερόλεπτα κάθε 20 λεπτά, και να
  σηκωθείς κάθε 60 λεπτά, με μια γραμμή και το καμπανάκι του τερματικού. Μετράει μόνο ο χρόνος
  στον υπολογιστή όπου το σύστημα το ξέρει (με desktop)· χωρίς desktop μετράει όλος ο χρόνος.",
    )
}

pub fn run(a: &mut Args) -> Result<i32, Fail> {
    if a.help {
        println!("{}", help());
        return Ok(EXIT_OK);
    }
    if a.after.is_some() {
        return Err(Fail::Usage(tr("breaks takes no command after --", "το breaks δεν δέχεται εντολή μετά το --").into()));
    }
    let o = options(&mut a.rest)?;
    let el = greek();
    let probe = crate::idle::Probe::new();
    let knows = probe.idle_ms().is_some();
    let mut parts = vec![];
    if let Some(x) = o.eyes {
        parts.push(format!("{} {}", tr("eyes every", "μάτια κάθε"), time::human(x, el)));
    }
    if let Some(x) = o.stand {
        parts.push(format!("{} {}", tr("stand every", "όρθιος κάθε"), time::human(x, el)));
    }
    out::say(&format!(
        "{} {}. {}",
        tr("Break reminders on:", "Υπενθυμίσεις διαλείμματος:"),
        parts.join(", "),
        tr("Ctrl+C to stop.", "Ctrl+C για διακοπή.")
    ));
    if !knows {
        out::say(tr(
            "(without a desktop the time counts all the time, not only while you use the computer)",
            "(χωρίς desktop μετράει όλος ο χρόνος, όχι μόνο όσο χρησιμοποιείς τον υπολογιστή)",
        ));
    }
    let mut s = State::default();
    let mut next = 0.0;
    loop {
        if crate::cancelled() {
            out::say(tr("Stopped.", "Σταμάτησε."));
            return Ok(EXIT_CANCELLED);
        }
        let now = time::wall();
        if now >= next {
            next = now + SAMPLE_EVERY;
            let active = probe.idle_ms().map(|ms| ms < ACTIVE_MS).unwrap_or(true);
            s.step(now, active);
            if let Some(d) = s.due(&o) {
                let clock = time::clock_in(0);
                out::alert(&match d {
                    Due::Eyes => format!("♪ {clock}  {}", tr("Eyes: look about 6 m away for 20 seconds.", "Μάτια: κοίτα περίπου 6 μέτρα μακριά για 20 δευτερόλεπτα.")),
                    Due::Stand => format!("♪ {clock}  {}", tr("Stand up and walk for a few minutes.", "Σήκω και περπάτα λίγα λεπτά.")),
                });
                s.done(d);
            }
            let mut st = vec![];
            if let Some(x) = o.eyes {
                st.push(format!("{} {}", tr("eyes in", "μάτια σε"), time::human((x as f64 - s.e).max(0.0) as u64, el)));
            }
            if let Some(x) = o.stand {
                st.push(format!("{} {}", tr("stand in", "όρθιος σε"), time::human((x as f64 - s.s).max(0.0) as u64, el)));
            }
            out::status(&st.join(" · "));
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| x.to_string()).collect()
    }

    const O: Options = Options { eyes: Some(1200), stand: Some(3600) };

    fn use_for(s: &mut State, from: f64, secs: f64) -> f64 {
        let mut t = from;
        while t < from + secs {
            t += 10.0;
            s.step(t, true);
        }
        t
    }

    #[test]
    fn eyes_after_twenty_minutes_of_use() {
        let mut s = State::default();
        let t = use_for(&mut s, 1000.0, 1190.0);
        assert_eq!(s.due(&O), None);
        use_for(&mut s, t, 20.0);
        assert_eq!(s.due(&O), Some(Due::Eyes));
        s.done(Due::Eyes);
        assert_eq!(s.due(&O), None);
    }

    #[test]
    fn time_away_is_a_break() {
        let mut s = State::default();
        let t = use_for(&mut s, 1000.0, 1000.0);
        // Two minutes away: the eyes rested, the stand count goes on.
        s.step(t + 120.0, true);
        assert_eq!(s.e, 0.0);
        assert!(s.s > 900.0);
        // Five minutes away: both start again.
        s.step(t + 500.0, true);
        assert_eq!((s.e, s.s), (0.0, 0.0));
        // Samples while away do not count.
        s.step(t + 510.0, false);
        assert_eq!(s.at, t + 500.0);
    }

    #[test]
    fn stand_comes_first_and_rests_the_eyes() {
        let mut s = State { e: 1500.0, s: 3600.0, at: 1.0 };
        assert_eq!(s.due(&O), Some(Due::Stand));
        s.done(Due::Stand);
        assert_eq!((s.e, s.s), (0.0, 0.0));
    }

    #[test]
    fn options_and_their_limits() {
        assert_eq!(options(&mut v(&[])).unwrap(), O);
        assert_eq!(options(&mut v(&["--eyes", "off"])).unwrap().eyes, None);
        assert_eq!(options(&mut v(&["--stand", "45m"])).unwrap().stand, Some(2700));
        assert!(options(&mut v(&["--eyes", "off", "--stand", "OFF"])).is_err());
        assert!(options(&mut v(&["--eyes", "1m"])).is_err());
        assert!(options(&mut v(&["--stand", "4h"])).is_err());
    }
}
