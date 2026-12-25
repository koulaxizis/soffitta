//! soffitta focus [--focus 25m] [--break 5m] [--long 15m] [--rounds 4]
//!
//! Focus parts with short breaks and a long break after every few parts, one after the other
//! until you stop it. The rules are those of focus-core.js (shared by the Focus timer app and
//! orOS), here in Rust. Enter pauses and goes on, s skips, q stops; the bell rings at each end.

use crate::text::{greek, tr};
use crate::{no_more, out, take_value, time, Args, Fail, EXIT_CANCELLED, EXIT_OK};
use std::io::IsTerminal;
use std::sync::mpsc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Focus,
    Short,
    Long,
}

/// Lengths in seconds; `every`: a long break after this many focus parts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub focus: u64,
    pub short: u64,
    pub long: u64,
    pub every: u32,
}

impl Default for Options {
    fn default() -> Self {
        Options { focus: 25 * 60, short: 5 * 60, long: 15 * 60, every: 4 }
    }
}

impl Options {
    pub fn length(&self, p: Phase) -> u64 {
        match p {
            Phase::Focus => self.focus,
            Phase::Short => self.short,
            Phase::Long => self.long,
        }
    }
}

/// focus-core's state. Times are seconds by the wall clock.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub phase: Phase,
    /// Focus parts behind us (finished or skipped), for the round.
    pub done: u32,
    pub left: f64,
    pub ends_at: f64,
    pub running: bool,
}

impl State {
    pub fn new(o: &Options) -> Self {
        State { phase: Phase::Focus, done: 0, left: o.focus as f64, ends_at: 0.0, running: false }
    }
    pub fn left(&self, now: f64) -> f64 {
        if self.running {
            (self.ends_at - now).max(0.0)
        } else {
            self.left
        }
    }
    pub fn start(&mut self, now: f64) {
        if !self.running {
            self.ends_at = now + self.left;
            self.running = true;
        }
    }
    pub fn pause(&mut self, now: f64) {
        if self.running {
            self.left = (self.ends_at - now).max(0.0);
            self.running = false;
        }
    }
    /// To the next part, stopped.
    pub fn skip(&mut self, o: &Options) {
        if self.phase == Phase::Focus {
            self.done += 1;
            self.phase = if self.done % o.every == 0 { Phase::Long } else { Phase::Short };
        } else {
            self.phase = Phase::Focus;
        }
        self.left = o.length(self.phase) as f64;
        self.running = false;
        self.ends_at = 0.0;
    }
    /// The part that just ended, if one did; the next one starts by itself.
    pub fn tick(&mut self, now: f64, o: &Options) -> Option<Phase> {
        if !self.running || now < self.ends_at {
            return None;
        }
        let ended = self.phase;
        self.skip(o);
        self.start(now);
        Some(ended)
    }
    /// Which focus part of the round this is, 1..=every.
    pub fn round(&self, o: &Options) -> u32 {
        self.done % o.every + 1
    }
}

fn length(rest: &mut Vec<String>, name: &str, default: u64, min_m: u64, max_m: u64) -> Result<u64, String> {
    match take_value(rest, name)? {
        None => Ok(default),
        Some(w) => {
            let s = time::parse_duration(&w).ok_or_else(|| format!("{name}: {} \"{w}\"", tr("not a length of time:", "δεν είναι διάρκεια:")))?;
            if s < min_m * 60 || s > max_m * 60 {
                return Err(format!("{name}: {} {min_m}–{max_m} {}", tr("between", "από"), tr("minutes", "λεπτά")));
            }
            Ok(s)
        }
    }
}

pub fn options(rest: &mut Vec<String>) -> Result<Options, String> {
    let d = Options::default();
    let focus = length(rest, "--focus", d.focus, 1, 180)?;
    let short = length(rest, "--break", d.short, 1, 60)?;
    let long = length(rest, "--long", d.long, 1, 120)?;
    let every = match take_value(rest, "--rounds")? {
        None => d.every,
        Some(w) => match w.parse::<u32>() {
            Ok(n) if (2..=12).contains(&n) => n,
            _ => return Err(format!("--rounds: {}", tr("a number from 2 to 12", "αριθμός από 2 έως 12"))),
        },
    };
    no_more(rest)?;
    Ok(Options { focus, short, long, every })
}

fn name(p: Phase) -> &'static str {
    match p {
        Phase::Focus => tr("Focus", "Εστίαση"),
        Phase::Short => tr("Break", "Διάλειμμα"),
        Phase::Long => tr("Long break", "Μεγάλο διάλειμμα"),
    }
}

fn title(s: &State, o: &Options) -> String {
    match s.phase {
        Phase::Focus => format!("{} {}/{} · {}", name(s.phase), s.round(o), o.every, time::left(o.length(s.phase))),
        _ => format!("{} · {}", name(s.phase), time::left(o.length(s.phase))),
    }
}

enum Key {
    Pause,
    Skip,
    Quit,
}

fn help() -> &'static str {
    tr(
        "soffitta focus [--focus 25m] [--break 5m] [--long 15m] [--rounds 4]

  Focus parts and breaks, one after the other, with a long break after every 4 focus parts.
  Enter pauses and goes on, s then Enter skips the part, q then Enter (or Ctrl+C) stops and
  shows how much you focused. The terminal's bell rings at the end of each part.",
        "soffitta focus [--focus 25m] [--break 5m] [--long 15m] [--rounds 4]

  Εστίαση και διαλείμματα, το ένα μετά το άλλο, με μεγάλο διάλειμμα κάθε 4 εστιάσεις.
  Enter: παύση και συνέχεια· s και Enter: παράλειψη· q και Enter (ή Ctrl+C): τέλος, με το
  πόσο εστίασες. Το καμπανάκι του τερματικού χτυπά στο τέλος κάθε μέρους.",
    )
}

pub fn run(a: &mut Args) -> Result<i32, Fail> {
    if a.help {
        println!("{}", help());
        return Ok(EXIT_OK);
    }
    if a.after.is_some() {
        return Err(Fail::Usage(tr("focus takes no command after --", "το focus δεν δέχεται εντολή μετά το --").into()));
    }
    let o = options(&mut a.rest)?;
    let el = greek();
    // Keys only when someone types in this terminal.
    let (tx, rx) = mpsc::channel::<Key>();
    let keys = std::io::stdin().is_terminal();
    if keys {
        std::thread::spawn(move || {
            let mut line = String::new();
            loop {
                line.clear();
                match std::io::stdin().read_line(&mut line) {
                    Ok(0) | Err(_) => return,
                    Ok(_) => {}
                }
                let k = match line.trim().to_ascii_lowercase().as_str() {
                    "" | "p" => Key::Pause,
                    "s" => Key::Skip,
                    "q" => Key::Quit,
                    _ => continue,
                };
                if tx.send(k).is_err() {
                    return;
                }
            }
        });
    }
    let hint = if keys {
        tr("   (Enter: pause · s: skip · q or Ctrl+C: stop)", "   (Enter: παύση · s: παράλειψη · q ή Ctrl+C: τέλος)")
    } else {
        tr("   (Ctrl+C: stop)", "   (Ctrl+C: τέλος)")
    };
    let mut s = State::new(&o);
    let mut finished = 0u32;
    let mut focused = 0u64;
    out::say(&format!("{}{hint}", title(&s, &o)));
    s.start(time::wall());
    let code = loop {
        if crate::cancelled() {
            break EXIT_CANCELLED;
        }
        let now = time::wall();
        match rx.try_recv() {
            Ok(Key::Pause) if s.running => {
                s.pause(now);
                out::say(tr("Paused. Enter goes on.", "Παύση. Με Enter συνεχίζει."));
            }
            Ok(Key::Pause) => s.start(now),
            Ok(Key::Skip) => {
                s.skip(&o);
                out::say(&title(&s, &o));
                s.start(now);
            }
            Ok(Key::Quit) => break EXIT_OK,
            Err(_) => {}
        }
        if let Some(ended) = s.tick(now, &o) {
            if ended == Phase::Focus {
                finished += 1;
                focused += o.focus;
            }
            let msg = match (ended, s.phase) {
                (Phase::Focus, next) => format!("♪ {} {} {}.", tr("Focus done.", "Τέλος εστίασης."), name(next), time::human(o.length(next), el)),
                _ => format!("♪ {} {} {}.", tr("Break over.", "Τέλος διαλείμματος."), name(Phase::Focus), time::human(o.focus, el)),
            };
            out::alert(&msg);
            out::say(&title(&s, &o));
        }
        let left = s.left(now).ceil() as u64;
        let paused = if s.running { "" } else { tr(" · paused", " · παύση") };
        out::status(&format!("{} {}{paused}", time::left(left), tr("left", "απομένουν")));
        std::thread::sleep(std::time::Duration::from_millis(200));
    };
    if finished == 0 {
        out::say(tr("No focus part finished this time.", "Καμία εστίαση δεν ολοκληρώθηκε αυτή τη φορά."));
    } else {
        out::good(&format!(
            "{} {finished} {} · {}",
            tr("This time:", "Αυτή τη φορά:"),
            if finished == 1 { tr("focus part", "εστίαση") } else { tr("focus parts", "εστιάσεις") },
            time::human(focused, el)
        ));
    }
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn a_long_break_after_every_four() {
        let o = Options::default();
        let mut s = State::new(&o);
        let mut now = 0.0;
        s.start(now);
        let mut seen = vec![];
        for _ in 0..8 {
            now += s.left(now);
            seen.push(s.tick(now, &o).unwrap());
            assert!(s.running, "the next part starts by itself");
        }
        use Phase::*;
        assert_eq!(seen, vec![Focus, Short, Focus, Short, Focus, Short, Focus, Long]);
        assert_eq!(s.phase, Focus);
        assert_eq!(s.round(&o), 1);
    }

    #[test]
    fn pause_keeps_the_time_left() {
        let o = Options::default();
        let mut s = State::new(&o);
        s.start(100.0);
        s.pause(400.0);
        assert_eq!(s.left(10_000.0), 25.0 * 60.0 - 300.0);
        assert_eq!(s.tick(10_000.0, &o), None);
        s.start(10_000.0);
        assert_eq!(s.left(10_000.0), 1200.0);
    }

    #[test]
    fn skip_moves_on_stopped() {
        let o = Options { every: 2, ..Options::default() };
        let mut s = State::new(&o);
        s.skip(&o);
        assert_eq!((s.phase, s.running, s.left), (Phase::Short, false, 300.0));
        s.skip(&o);
        s.skip(&o);
        assert_eq!(s.phase, Phase::Long);
    }

    #[test]
    fn options_and_their_limits() {
        assert_eq!(options(&mut v(&[])).unwrap(), Options::default());
        let o = options(&mut v(&["--focus", "50m", "--break=10", "--rounds", "3"])).unwrap();
        assert_eq!((o.focus, o.short, o.every), (3000, 600, 3));
        for bad in [&["--focus", "181m"][..], &["--break", "30s"], &["--rounds", "1"], &["--rounds", "x"], &["--long"], &["--color"]] {
            assert!(options(&mut v(bad)).is_err(), "{bad:?}");
        }
    }
}
