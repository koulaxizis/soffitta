//! soffitta shutdown in 45m | at 23:00 [--restart | --sleep]
//!
//! Counts down while it runs and then does the action; Ctrl+C cancels. Nothing is scheduled in
//! the system, so when this program ends early nothing happens.

use crate::power::Action;
use crate::text::{greek, tr};
use crate::{no_more, out, take_flag, time, Args, Fail, EXIT_CANCELLED, EXIT_OK};

/// At most a week ahead.
const MAX: u64 = 7 * 86_400;
const WARN_AT: u64 = 60;

#[derive(Debug, PartialEq)]
pub struct Plan {
    pub action: Action,
    /// Seconds from now.
    pub secs: u64,
}

pub fn plan(rest: &mut Vec<String>, now: u32) -> Result<Plan, String> {
    let restart = take_flag(rest, "--restart");
    let sleep = take_flag(rest, "--sleep");
    let action = match (restart, sleep) {
        (true, true) => return Err(tr("use --restart or --sleep, not both", "βάλε --restart ή --sleep, όχι και τα δύο").into()),
        (true, false) => Action::Restart,
        (false, true) => Action::Sleep,
        _ => Action::Shutdown,
    };
    let usage = || tr("say when: soffitta shutdown in 30m, or at 23:00", "πες πότε: soffitta shutdown in 30m, ή at 23:00").to_string();
    let secs = match rest.first().map(String::as_str) {
        Some("in") if rest.len() >= 2 => {
            let w = rest[1].clone();
            rest.drain(..2);
            time::parse_duration(&w).ok_or_else(|| format!("{}: \"{w}\"", tr("not a length of time", "δεν είναι διάρκεια")))?
        }
        Some("at") if rest.len() >= 2 => {
            let w = rest[1].clone();
            rest.drain(..2);
            let (h, m) = time::parse_clock(&w).ok_or_else(|| format!("{}: \"{w}\"", tr("not a clock time (like 23:00)", "δεν είναι ώρα (π.χ. 23:00)")))?;
            time::seconds_until(now, h, m)
        }
        // "soffitta shutdown 30m" works too.
        Some(w) if time::parse_duration(w).is_some() => {
            let s = time::parse_duration(w).unwrap();
            rest.remove(0);
            s
        }
        _ => return Err(usage()),
    };
    no_more(rest)?;
    if secs == 0 || secs > MAX {
        return Err(tr("pick a time between 1 second and 7 days", "διάλεξε χρόνο από 1 δευτερόλεπτο έως 7 μέρες").into());
    }
    Ok(Plan { action, secs })
}

fn help() -> &'static str {
    tr(
        "soffitta shutdown in 45m | at 23:00 [--restart | --sleep]

  Shuts down (or restarts, or puts to sleep) when the time is up, with a warning 1 minute
  before. It counts while it runs: Ctrl+C, or closing the terminal, cancels.
  On Linux and macOS without a desktop (e.g. over SSH) it may need sudo.",
        "soffitta shutdown in 45m | at 23:00 [--restart | --sleep]

  Σβήνει (ή κάνει επανεκκίνηση, ή βάζει σε ύπνο) όταν έρθει η ώρα, με προειδοποίηση 1 λεπτό
  πριν. Μετράει όσο τρέχει: Ctrl+C, ή κλείσιμο του τερματικού, το ακυρώνει.
  Σε Linux και macOS χωρίς desktop (π.χ. μέσω SSH) μπορεί να χρειαστεί sudo.",
    )
}

pub fn run(a: &mut Args) -> Result<i32, Fail> {
    if a.help {
        println!("{}", help());
        return Ok(EXIT_OK);
    }
    if a.after.is_some() {
        return Err(Fail::Usage(tr("shutdown takes no command after --", "το shutdown δεν δέχεται εντολή μετά το --").into()));
    }
    let p = plan(&mut a.rest, time::local_now())?;
    let el = greek();
    let what = match p.action {
        Action::Shutdown => tr("Shutdown", "Σβήσιμο"),
        Action::Restart => tr("Restart", "Επανεκκίνηση"),
        Action::Sleep => tr("Sleep", "Ύπνος"),
    };
    out::say(&format!(
        "{what} {} {} ({} {}). {}",
        tr("at", "στις"),
        time::clock_in(p.secs),
        tr("in", "σε"),
        time::human(p.secs, el),
        tr("Ctrl+C to cancel.", "Ctrl+C για ακύρωση.")
    ));
    let warn = p.secs > WARN_AT;
    let finished = time::wait(p.secs, |left| {
        if warn && left == WARN_AT {
            out::alert(tr("1 minute left. Ctrl+C to cancel.", "Μένει 1 λεπτό. Ctrl+C για ακύρωση."));
        }
        out::status(&format!("{} {}", time::left(left), tr("left", "απομένουν")));
    });
    if !finished {
        out::say(tr("Cancelled. Nothing will happen.", "Ακυρώθηκε. Δεν θα γίνει τίποτα."));
        return Ok(EXIT_CANCELLED);
    }
    out::say(match p.action {
        Action::Shutdown => tr("Shutting down now.", "Σβήνει τώρα."),
        Action::Restart => tr("Restarting now.", "Επανεκκίνηση τώρα."),
        Action::Sleep => tr("Going to sleep now.", "Ύπνος τώρα."),
    });
    crate::power::run(p.action).map_err(|e| Fail::Failed(failure(p.action, &e)))?;
    Ok(EXIT_OK)
}

fn failure(action: Action, detail: &str) -> String {
    let what = match action {
        Action::Shutdown => tr("Cannot shut down", "Δεν μπορεί να σβήσει"),
        Action::Restart => tr("Cannot restart", "Δεν μπορεί να κάνει επανεκκίνηση"),
        Action::Sleep => tr("Cannot go to sleep", "Δεν μπορεί να μπει σε ύπνο"),
    };
    #[cfg(unix)]
    if !crate::power::is_root() {
        let line: Vec<String> = std::env::args().skip(1).collect();
        return format!(
            "{what}: {} {} sudo soffitta {} ({detail})",
            tr("this needs admin rights.", "χρειάζονται δικαιώματα διαχειριστή."),
            tr("Try:", "Δοκίμασε:"),
            line.join(" ")
        );
    }
    format!("{what}: {detail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn in_and_at() {
        assert_eq!(plan(&mut v(&["in", "45m"]), 0).unwrap(), Plan { action: Action::Shutdown, secs: 2700 });
        assert_eq!(plan(&mut v(&["30"]), 0).unwrap().secs, 1800);
        let p = plan(&mut v(&["at", "23:00", "--restart"]), 22 * 3600).unwrap();
        assert_eq!(p, Plan { action: Action::Restart, secs: 3600 });
        assert_eq!(plan(&mut v(&["--sleep", "in", "1h"]), 0).unwrap().action, Action::Sleep);
    }

    #[test]
    fn mistakes_are_refused() {
        for bad in [
            &["in"][..],
            &[],
            &["in", "soon"],
            &["at", "25:00"],
            &["in", "8d"],
            &["in", "0"],
            &["in", "200h"],
            &["in", "5m", "--restart", "--sleep"],
            &["in", "5m", "extra"],
        ] {
            assert!(plan(&mut v(bad), 0).is_err(), "{bad:?}");
        }
    }
}
