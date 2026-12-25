//! soffitta awake for 2h | until 18:30 | -- <command> [--screen]
//!
//! Keeps the computer (and with --screen the screen) awake for a time, until a clock time,
//! while a command runs, or (with nothing) until Ctrl+C.

use crate::text::{greek, tr};
use crate::{no_more, out, take_flag, time, Args, Fail, EXIT_CANCELLED, EXIT_FAILED, EXIT_OK};

const MAX: u64 = 7 * 86_400;

#[derive(Debug, PartialEq)]
pub enum Until {
    /// Seconds from now.
    Time(u64),
    /// While this program runs (program and its arguments).
    Command(Vec<String>),
    /// Until Ctrl+C.
    Stopped,
}

#[derive(Debug, PartialEq)]
pub struct Plan {
    pub until: Until,
    pub screen: bool,
}

pub fn plan(rest: &mut Vec<String>, after: Option<Vec<String>>, now: u32) -> Result<Plan, String> {
    let screen = take_flag(rest, "--screen");
    let timed = match rest.first().map(String::as_str) {
        Some("for") if rest.len() >= 2 => {
            let w = rest[1].clone();
            rest.drain(..2);
            Some(time::parse_duration(&w).ok_or_else(|| format!("{}: \"{w}\"", tr("not a length of time", "δεν είναι διάρκεια")))?)
        }
        Some("until") if rest.len() >= 2 => {
            let w = rest[1].clone();
            rest.drain(..2);
            let (h, m) = time::parse_clock(&w).ok_or_else(|| format!("{}: \"{w}\"", tr("not a clock time (like 18:30)", "δεν είναι ώρα (π.χ. 18:30)")))?;
            Some(time::seconds_until(now, h, m))
        }
        Some(w) if time::parse_duration(w).is_some() => {
            let s = time::parse_duration(w).unwrap();
            rest.remove(0);
            Some(s)
        }
        _ => None,
    };
    no_more(rest)?;
    let until = match (timed, after) {
        (Some(_), Some(_)) => return Err(tr("use a time or a command, not both", "βάλε χρόνο ή εντολή, όχι και τα δύο").into()),
        (Some(s), None) => {
            if s == 0 || s > MAX {
                return Err(tr("pick a time between 1 second and 7 days", "διάλεξε χρόνο από 1 δευτερόλεπτο έως 7 μέρες").into());
            }
            Until::Time(s)
        }
        (None, Some(cmd)) if cmd.is_empty() => return Err(tr("which command? soffitta awake -- <command>", "ποια εντολή; soffitta awake -- <εντολή>").into()),
        (None, Some(cmd)) => Until::Command(cmd),
        (None, None) => Until::Stopped,
    };
    Ok(Plan { until, screen })
}

fn help() -> &'static str {
    tr(
        "soffitta awake for 2h | until 18:30 | -- <command> [--screen]

  The computer does not go to sleep for a time, until a clock time, while a command runs
  (it then ends with that command's exit code), or until Ctrl+C. --screen keeps the screen
  on too. The power settings are not changed; when this program ends, sleep is allowed again.",
        "soffitta awake for 2h | until 18:30 | -- <εντολή> [--screen]

  Ο υπολογιστής δεν κοιμάται για κάποιο χρόνο, έως μια ώρα, όσο τρέχει μια εντολή (και τότε
  τελειώνει με τον κωδικό εξόδου της), ή μέχρι το Ctrl+C. Με --screen μένει ανοιχτή και η
  οθόνη. Οι ρυθμίσεις ενέργειας δεν αλλάζουν· όταν τελειώσει, ο ύπνος επιτρέπεται ξανά.",
    )
}

pub fn run(a: &mut Args) -> Result<i32, Fail> {
    if a.help {
        println!("{}", help());
        return Ok(EXIT_OK);
    }
    let p = plan(&mut a.rest, a.after.take(), time::local_now())?;
    let hold = crate::hold::hold(p.screen).map_err(|e| Fail::Failed(format!("{}: {e}", tr("Cannot keep awake", "Δεν μπορεί να κρατήσει ξύπνιο"))))?;
    let what = if p.screen && hold.screen_held {
        tr("computer and screen", "υπολογιστή και οθόνη")
    } else {
        tr("computer", "υπολογιστή")
    };
    let keeping = tr("Keeping awake", "Κρατάω ξύπνιο");
    match &p.until {
        Until::Time(s) => out::say(&format!(
            "{keeping} ({what}) {} {}. {}",
            tr("until", "έως"),
            time::clock_in(*s),
            tr("Ctrl+C to stop.", "Ctrl+C για διακοπή.")
        )),
        Until::Command(cmd) => out::say(&if greek() {
            format!("{keeping} ({what}) όσο τρέχει το \"{}\".", cmd[0])
        } else {
            format!("{keeping} ({what}) while \"{}\" runs.", cmd[0])
        }),
        Until::Stopped => out::say(&format!("{keeping} ({what}) {}", tr("until you press Ctrl+C.", "μέχρι να πατήσεις Ctrl+C."))),
    }
    if p.screen && !hold.screen_held {
        out::alert(tr(
            "The screen cannot be kept on here; the computer stays awake.",
            "Η οθόνη δεν μπορεί να μείνει ανοιχτή εδώ· ο υπολογιστής μένει ξύπνιος.",
        ));
    }
    let code = match p.until {
        Until::Time(s) => {
            let finished = time::wait(s, |left| out::status(&format!("{} {}", time::left(left), tr("left", "απομένουν"))));
            if finished {
                out::good(tr("Time is up. Sleep allowed again.", "Τέλος χρόνου. Ο ύπνος επιτρέπεται ξανά."));
                EXIT_OK
            } else {
                out::say(tr("Stopped. Sleep allowed again.", "Σταμάτησε. Ο ύπνος επιτρέπεται ξανά."));
                EXIT_CANCELLED
            }
        }
        Until::Stopped => {
            let started = time::wall();
            while !crate::cancelled() {
                out::status(&format!("{} {}", tr("awake for", "ξύπνιος εδώ και"), time::left((time::wall() - started) as u64)));
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
            out::say(tr("Stopped. Sleep allowed again.", "Σταμάτησε. Ο ύπνος επιτρέπεται ξανά."));
            EXIT_CANCELLED
        }
        Until::Command(cmd) => {
            // The command shares the terminal; Ctrl+C reaches it too, and we wait for it to end.
            let status = std::process::Command::new(&cmd[0])
                .args(&cmd[1..])
                .status()
                .map_err(|e| Fail::Failed(format!("{}: {e}", cmd[0])))?;
            let code = exit_code(&status);
            if code == EXIT_OK {
                out::good(tr("Done. Sleep allowed again.", "Έγινε. Ο ύπνος επιτρέπεται ξανά."));
            } else {
                out::say(&format!(
                    "\"{}\" {} {code}. {}",
                    cmd[0],
                    tr("ended with exit code", "τελείωσε με κωδικό"),
                    tr("Sleep allowed again.", "Ο ύπνος επιτρέπεται ξανά.")
                ));
            }
            code
        }
    };
    // The hold ends here, with the program.
    let _ = hold.screen_held;
    Ok(code)
}

fn exit_code(status: &std::process::ExitStatus) -> i32 {
    if let Some(c) = status.code() {
        return c;
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(sig) = status.signal() {
            return 128 + sig;
        }
    }
    EXIT_FAILED
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn the_four_ways() {
        assert_eq!(plan(&mut v(&["for", "2h", "--screen"]), None, 0).unwrap(), Plan { until: Until::Time(7200), screen: true });
        assert_eq!(plan(&mut v(&["until", "18:30"]), None, 18 * 3600).unwrap().until, Until::Time(1800));
        assert_eq!(plan(&mut v(&[]), Some(v(&["rsync", "-a"])), 0).unwrap().until, Until::Command(v(&["rsync", "-a"])));
        assert_eq!(plan(&mut v(&[]), None, 0).unwrap().until, Until::Stopped);
    }

    #[test]
    fn mistakes_are_refused() {
        assert!(plan(&mut v(&["for", "2h"]), Some(v(&["make"])), 0).is_err());
        assert!(plan(&mut v(&[]), Some(vec![]), 0).is_err());
        assert!(plan(&mut v(&["for", "later"]), None, 0).is_err());
        assert!(plan(&mut v(&["until", "18"]), None, 0).is_err());
        assert!(plan(&mut v(&["--dim"]), None, 0).is_err());
    }
}
