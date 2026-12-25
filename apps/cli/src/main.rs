//! Soffitta from the command line: the timer tools (Shutdown timer, Keep awake, Focus timer,
//! Break reminder) without a window, for scripts and for computers without a desktop.
//!
//! One small program, `soffitta`, with a subcommand per tool. It never reads or writes the apps'
//! settings files: everything comes from the command line. No user text ever reaches a shell.
//! Exit codes: 0 done, 1 failed, 2 wrong use, 130 cancelled (Ctrl+C).

mod awake;
mod breaks;
mod focus;
mod hold;
mod idle;
mod out;
mod power;
mod shutdown;
mod text;
mod time;

use std::sync::atomic::{AtomicBool, Ordering};
use text::tr;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Set by Ctrl+C; every loop checks it a few times a second.
pub static CANCEL: AtomicBool = AtomicBool::new(false);

pub fn cancelled() -> bool {
    CANCEL.load(Ordering::SeqCst)
}

pub const EXIT_OK: i32 = 0;
pub const EXIT_FAILED: i32 = 1;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_CANCELLED: i32 = 130;

/// The command line after the global options were taken out.
#[derive(Debug, Default, PartialEq)]
pub struct Args {
    pub command: Option<String>,
    /// Words after the command, before `--`.
    pub rest: Vec<String>,
    /// Words after `--` (the program for `awake -- <command>`).
    pub after: Option<Vec<String>>,
    pub quiet: bool,
    pub lang: Option<String>,
    pub help: bool,
    pub version: bool,
}

pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut a = Args::default();
    let mut i = 0;
    while i < argv.len() {
        let w = argv[i].as_str();
        match w {
            "--" => {
                a.after = Some(argv[i + 1..].to_vec());
                break;
            }
            "-q" | "--quiet" => a.quiet = true,
            "-h" | "--help" => a.help = true,
            "-V" | "--version" => a.version = true,
            "--lang" => {
                i += 1;
                let v = argv.get(i).ok_or_else(|| "--lang needs en or el".to_string())?;
                a.lang = Some(v.clone());
            }
            _ if w.starts_with("--lang=") => a.lang = Some(w["--lang=".len()..].to_string()),
            _ if a.command.is_none() && !w.starts_with('-') => a.command = Some(w.to_string()),
            _ => a.rest.push(w.to_string()),
        }
        i += 1;
    }
    if let Some(l) = &a.lang {
        if l != "en" && l != "el" {
            return Err(format!("--lang: use en or el, not \"{l}\""));
        }
    }
    Ok(a)
}

/// Takes `--name value` out of `rest`; None when it is not there.
pub fn take_value(rest: &mut Vec<String>, name: &str) -> Result<Option<String>, String> {
    let eq = format!("{name}=");
    if let Some(i) = rest.iter().position(|w| w == name || w.starts_with(&eq)) {
        let w = rest.remove(i);
        if let Some(v) = w.strip_prefix(&eq) {
            return Ok(Some(v.to_string()));
        }
        if i < rest.len() {
            return Ok(Some(rest.remove(i)));
        }
        return Err(format!("{name} needs a value"));
    }
    Ok(None)
}

/// Takes the flag `name` out of `rest`.
pub fn take_flag(rest: &mut Vec<String>, name: &str) -> bool {
    if let Some(i) = rest.iter().position(|w| w == name) {
        rest.remove(i);
        true
    } else {
        false
    }
}

/// Anything left over is a mistake: say which word.
pub fn no_more(rest: &[String]) -> Result<(), String> {
    match rest.first() {
        None => Ok(()),
        Some(w) => Err(format!("{}: \"{w}\"", tr("unknown option", "άγνωστη επιλογή"))),
    }
}

fn help() -> String {
    let en = format!(
        "Soffitta {VERSION}: small timers for scripts and servers.

  soffitta shutdown  in 30m | at 23:00   [--restart | --sleep]
  soffitta awake     for 2h | until 18:30 | -- <command>   [--screen]
  soffitta focus     [--focus 25m] [--break 5m] [--long 15m] [--rounds 4]
  soffitta breaks    [--eyes 20m | --eyes off] [--stand 60m | --stand off]

  Times: 45m, 2h, 1h30m, 90s, or a plain number of minutes.
  --quiet     print nothing but errors
  --lang el   messages in Greek (also when the system is in Greek)
  Ctrl+C cancels. Exit: 0 done, 1 failed, 2 wrong use, 130 cancelled.

  soffitta <command> --help shows more. https://soffitta.site/#cli"
    );
    let el = format!(
        "Soffitta {VERSION}: μικρά χρονόμετρα για scripts και servers.

  soffitta shutdown  in 30m | at 23:00   [--restart | --sleep]
  soffitta awake     for 2h | until 18:30 | -- <εντολή>   [--screen]
  soffitta focus     [--focus 25m] [--break 5m] [--long 15m] [--rounds 4]
  soffitta breaks    [--eyes 20m | --eyes off] [--stand 60m | --stand off]

  Χρόνοι: 45m, 2h, 1h30m, 90s, ή σκέτος αριθμός λεπτών.
  --quiet     μόνο τα σφάλματα
  --lang en   μηνύματα στα αγγλικά
  Ctrl+C ακυρώνει. Έξοδος: 0 έγινε, 1 απέτυχε, 2 λάθος χρήση, 130 ακυρώθηκε.

  Με soffitta <εντολή> --help βλέπεις περισσότερα. https://soffitta.site/#cli"
    );
    tr(&en, &el).to_string()
}

fn run(argv: &[String]) -> i32 {
    let mut a = match parse_args(argv) {
        Ok(a) => a,
        Err(e) => {
            out::error(&e);
            return EXIT_USAGE;
        }
    };
    text::init(a.lang.as_deref());
    out::init(a.quiet);
    if a.version {
        println!("soffitta {VERSION}");
        return EXIT_OK;
    }
    let command = a.command.clone();
    let result = match command.as_deref() {
        None => {
            println!("{}", help());
            return if a.help { EXIT_OK } else { EXIT_USAGE };
        }
        Some("help") => {
            println!("{}", help());
            return EXIT_OK;
        }
        Some("shutdown") => shutdown::run(&mut a),
        Some("awake") => awake::run(&mut a),
        Some("focus") => focus::run(&mut a),
        Some("breaks") => breaks::run(&mut a),
        Some(other) => {
            out::error(&format!("{}: \"{other}\". soffitta --help", tr("unknown command", "άγνωστη εντολή")));
            return EXIT_USAGE;
        }
    };
    match result {
        Ok(code) => code,
        Err(Fail::Usage(e)) => {
            out::error(&e);
            EXIT_USAGE
        }
        Err(Fail::Failed(e)) => {
            out::error(&e);
            EXIT_FAILED
        }
    }
}

/// Why a command stopped early.
#[derive(Debug)]
pub enum Fail {
    /// Wrong use (exit 2).
    Usage(String),
    /// It could not do it (exit 1).
    Failed(String),
}

impl From<String> for Fail {
    fn from(s: String) -> Self {
        Fail::Usage(s)
    }
}

fn main() {
    let _ = ctrlc::set_handler(|| CANCEL.store(true, Ordering::SeqCst));
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let code = run(&argv);
    out::finish();
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn global_options_anywhere_before_the_double_dash() {
        let a = parse_args(&v(&["shutdown", "in", "30m", "--quiet", "--lang", "el"])).unwrap();
        assert_eq!(a.command.as_deref(), Some("shutdown"));
        assert_eq!(a.rest, v(&["in", "30m"]));
        assert!(a.quiet);
        assert_eq!(a.lang.as_deref(), Some("el"));
    }

    #[test]
    fn words_after_double_dash_are_kept_as_they_are() {
        let a = parse_args(&v(&["awake", "--screen", "--", "rsync", "--quiet", "-a"])).unwrap();
        assert_eq!(a.rest, v(&["--screen"]));
        assert_eq!(a.after, Some(v(&["rsync", "--quiet", "-a"])));
        assert!(!a.quiet);
    }

    #[test]
    fn only_two_languages() {
        assert!(parse_args(&v(&["--lang", "de", "focus"])).is_err());
        assert!(parse_args(&v(&["--lang=el", "focus"])).is_ok());
        assert!(parse_args(&v(&["focus", "--lang"])).is_err());
    }

    #[test]
    fn values_and_flags_are_taken_out() {
        let mut r = v(&["--focus", "50m", "--break=10m", "--screen"]);
        assert_eq!(take_value(&mut r, "--focus").unwrap().as_deref(), Some("50m"));
        assert_eq!(take_value(&mut r, "--break").unwrap().as_deref(), Some("10m"));
        assert_eq!(take_value(&mut r, "--long").unwrap(), None);
        assert!(take_flag(&mut r, "--screen"));
        assert!(r.is_empty());
        let mut r = v(&["--focus"]);
        assert!(take_value(&mut r, "--focus").is_err());
    }
}
