//! What the person sees. Plain lines when the output goes to a file or a pipe; on a terminal
//! also a countdown line that updates in place, a bell for reminders and a little colour
//! (not with NO_COLOR). --quiet prints nothing but errors.

use std::io::{IsTerminal, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static QUIET: AtomicBool = AtomicBool::new(false);
static TTY: AtomicBool = AtomicBool::new(false);
static ANSI: AtomicBool = AtomicBool::new(false);
/// A countdown line is on the screen and the next line must replace it.
static STATUS: AtomicBool = AtomicBool::new(false);
/// The countdown text now on the screen, so an unchanged one is not written again.
static LAST: Mutex<String> = Mutex::new(String::new());

pub fn init(quiet: bool) {
    QUIET.store(quiet, Ordering::SeqCst);
    let tty = std::io::stdout().is_terminal();
    TTY.store(tty, Ordering::SeqCst);
    let ansi = tty && std::env::var_os("NO_COLOR").is_none() && enable_ansi();
    ANSI.store(ansi, Ordering::SeqCst);
}

#[cfg(windows)]
fn enable_ansi() -> bool {
    use windows_sys::Win32::System::Console::{
        GetConsoleMode, GetStdHandle, SetConsoleMode, ENABLE_VIRTUAL_TERMINAL_PROCESSING, STD_OUTPUT_HANDLE,
    };
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0;
        GetConsoleMode(h, &mut mode) != 0 && SetConsoleMode(h, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0
    }
}

#[cfg(unix)]
fn enable_ansi() -> bool {
    std::env::var("TERM").map(|t| t != "dumb").unwrap_or(true)
}

fn quiet() -> bool {
    QUIET.load(Ordering::SeqCst)
}

/// True when someone is watching a terminal (and not --quiet).
pub fn live() -> bool {
    !quiet() && TTY.load(Ordering::SeqCst)
}

fn clear_status(w: &mut impl Write) {
    if STATUS.swap(false, Ordering::SeqCst) {
        if ANSI.load(Ordering::SeqCst) {
            let _ = write!(w, "\r\x1b[2K");
        } else {
            let _ = write!(w, "\r{:60}\r", "");
        }
    }
}

fn line(msg: &str, colour: Option<&str>, bell: bool) {
    if quiet() {
        return;
    }
    let mut w = std::io::stdout().lock();
    clear_status(&mut w);
    if bell && TTY.load(Ordering::SeqCst) {
        let _ = write!(w, "\x07");
    }
    match colour.filter(|_| ANSI.load(Ordering::SeqCst)) {
        Some(c) => {
            let _ = writeln!(w, "\x1b[{c}m{msg}\x1b[0m");
        }
        None => {
            let _ = writeln!(w, "{msg}");
        }
    }
    let _ = w.flush();
}

/// An ordinary line.
pub fn say(msg: &str) {
    line(msg, None, false);
}

/// Something to notice: a warning or a reminder, with the terminal's bell.
pub fn alert(msg: &str) {
    line(msg, Some("33"), true);
}

/// The end of something that went well.
pub fn good(msg: &str) {
    line(msg, Some("32"), false);
}

/// The countdown line, rewritten in place; only on a terminal.
pub fn status(msg: &str) {
    if !live() {
        return;
    }
    if STATUS.load(Ordering::SeqCst) {
        if let Ok(last) = LAST.lock() {
            if *last == msg {
                return;
            }
        }
    }
    if let Ok(mut last) = LAST.lock() {
        *last = msg.to_string();
    }
    let mut w = std::io::stdout().lock();
    if ANSI.load(Ordering::SeqCst) {
        let _ = write!(w, "\r\x1b[2K\x1b[2m  {msg}\x1b[0m");
    } else {
        let _ = write!(w, "\r  {msg:<58}");
    }
    let _ = w.flush();
    STATUS.store(true, Ordering::SeqCst);
}

/// Errors always show, on stderr.
pub fn error(msg: &str) {
    let mut w = std::io::stdout().lock();
    clear_status(&mut w);
    let _ = w.flush();
    eprintln!("soffitta: {msg}");
}

/// Leaves the terminal tidy before the program ends.
pub fn finish() {
    let mut w = std::io::stdout().lock();
    clear_status(&mut w);
    let _ = w.flush();
}
