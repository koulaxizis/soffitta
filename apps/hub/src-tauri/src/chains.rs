//! Chains: steps that run one after the other (Junk cleaner → Auto-clicker for 10 minutes →
//! Sleep in 60 minutes). The page keeps the list and the order; this file checks every chain
//! before it is saved, and runs one tool step at a time.
//!
//! How a tool step runs (the tool side is chain.rs / chain.js, the same in every such tool):
//! - The Hub writes `soffitta-chain-step.json` in the tools folder ({"v":1,"name","lang","params"})
//!   and opens the installed tool with `--chain <that file>` (on a Mac: `open -W -n … --args`).
//! - The tool does the step in its own window and writes `<file>.result` ({"ok","stop","summary"})
//!   before it closes. A tool that closes without one counts as stopped.
//! - Stop creates `<file>.stop`; the tool notices it, writes "stopped" and closes. If it is still
//!   open 5 seconds later, the Hub ends it (Windows and Linux).
//!
//! The values of a step come from here, built from a checked `Step`; nothing else is passed on.

use crate::core::{self, Res};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const MAX_CHAINS: usize = 30;
pub const MAX_STEPS: usize = 12;
const STEP_FILE: &str = "soffitta-chain-step.json";
const CLEANER_IDS: [&str; 7] = ["temp", "thumbs", "trash", "crash", "logs", "shader", "browser"];
const ACTIONS: [&str; 3] = ["shutdown", "restart", "sleep"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Step {
    /// cleaner, backup, clicker, awake, wait or shutdown.
    pub tool: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Chain {
    pub name: String,
    pub steps: Vec<Step>,
}

fn minutes(s: &Step, max: u32) -> Res<u32> {
    match s.minutes {
        Some(m) if (1..=max).contains(&m) => Ok(m),
        _ => Err(format!("{}: minutes 1–{max}", s.tool)),
    }
}

/// The step as it is kept: only the values its tool uses, each checked.
pub fn check_step(s: &Step) -> Res<Step> {
    let plain = |tool: &str| Step { tool: tool.into(), minutes: None, action: None, ids: None };
    Ok(match s.tool.as_str() {
        "cleaner" => {
            let mut ids: Vec<String> = Vec::new();
            for id in s.ids.as_deref().unwrap_or_default() {
                if !CLEANER_IDS.contains(&id.as_str()) {
                    return Err("cleaner: unknown category".into());
                }
                if !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
            if ids.is_empty() {
                return Err("cleaner: no category".into());
            }
            Step { ids: Some(ids), ..plain("cleaner") }
        }
        "backup" => plain("backup"),
        "clicker" => Step { minutes: Some(minutes(s, 600)?), ..plain("clicker") },
        "awake" | "wait" => Step { minutes: Some(minutes(s, 1440)?), ..plain(&s.tool) },
        "shutdown" => {
            let a = s.action.as_deref().filter(|a| ACTIONS.contains(a)).ok_or("shutdown: unknown action")?;
            Step { minutes: Some(minutes(s, 600)?), action: Some(a.into()), ..plain("shutdown") }
        }
        _ => return Err("unknown step".into()),
    })
}

pub fn check_chain(c: &Chain) -> Res<Chain> {
    let name: String = c.name.chars().filter(|ch| !ch.is_control()).collect::<String>().trim().chars().take(60).collect();
    if name.is_empty() {
        return Err("no name".into());
    }
    if c.steps.is_empty() || c.steps.len() > MAX_STEPS {
        return Err("1–12 steps".into());
    }
    let steps = c.steps.iter().map(check_step).collect::<Res<Vec<_>>>()?;
    // Shutting down, restarting or sleeping ends the chain, so it can only be the last step.
    if steps[..steps.len() - 1].iter().any(|s| s.tool == "shutdown") {
        return Err("shutdown must be last".into());
    }
    Ok(Chain { name, steps })
}

pub fn check_chains(list: &[Chain]) -> Res<Vec<Chain>> {
    if list.len() > MAX_CHAINS {
        return Err("too many chains".into());
    }
    list.iter().map(check_chain).collect()
}

/// What the tool gets as "params".
pub fn params(s: &Step) -> Value {
    match s.tool.as_str() {
        "cleaner" => json!({ "ids": s.ids }),
        "shutdown" => json!({ "action": s.action, "minutes": s.minutes }),
        "clicker" | "awake" => json!({ "minutes": s.minutes }),
        _ => json!({}),
    }
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Outcome {
    pub ok: bool,
    pub stop: bool,
    pub summary: String,
}

/// The tool's answer, or "closed" when it wrote none.
pub fn read_outcome(step_file: &Path) -> Outcome {
    let v: Option<Value> = std::fs::read_to_string(with_ext(step_file, ".result"))
        .ok()
        .filter(|t| t.len() < 4096)
        .and_then(|t| serde_json::from_str(&t).ok());
    match v {
        Some(v) if v["ok"].is_boolean() => Outcome {
            ok: v["ok"] == true,
            stop: v["stop"] == true,
            summary: v["summary"].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(200).collect(),
        },
        _ => Outcome { ok: false, stop: true, summary: "closed".into() },
    }
}

fn with_ext(file: &Path, ext: &str) -> PathBuf {
    let mut s = file.as_os_str().to_owned();
    s.push(ext);
    PathBuf::from(s)
}

/// The one step running now: its file and process, so Stop can reach it.
struct Running {
    file: PathBuf,
    child: Child,
    kill_at: Option<Instant>,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);

fn clear_files(file: &Path) {
    for ext in [".result", ".result.tmp", ".stop"] {
        let _ = std::fs::remove_file(with_ext(file, ext));
    }
}

/// Opens the installed tool for one step and waits until it closes.
pub fn run_tool(tools_dir: &Path, exe: &Path, chain_name: &str, lang: &str, step: &Step) -> Res<Outcome> {
    let step = check_step(step)?;
    if step.tool == "wait" {
        return Err("wait runs in the page".into());
    }
    if RUNNING.lock().map_err(|_| "busy")?.is_some() {
        return Err("busy".into());
    }
    let file = tools_dir.join(STEP_FILE);
    clear_files(&file);
    let body = json!({ "v": 1, "name": chain_name, "lang": if lang == "en" { "en" } else { "el" }, "params": params(&step) });
    std::fs::write(&file, body.to_string()).map_err(|e| e.to_string())?;

    let mut cmd = if core::os() == "macos" {
        let mut c = Command::new("/usr/bin/open");
        c.arg("-W").arg("-n").arg(exe).arg("--args");
        c
    } else {
        Command::new(exe)
    };
    cmd.arg("--chain").arg(&file).current_dir(tools_dir);
    let child = cmd.spawn().map_err(|e| e.to_string())?;
    *RUNNING.lock().map_err(|_| "busy")? = Some(Running { file: file.clone(), child, kill_at: None });

    loop {
        std::thread::sleep(Duration::from_millis(250));
        let mut guard = RUNNING.lock().map_err(|_| "busy")?;
        let Some(r) = guard.as_mut() else { break };
        if matches!(r.child.try_wait(), Ok(Some(_)) | Err(_)) {
            break;
        }
        if r.kill_at.is_some_and(|t| Instant::now() >= t) {
            let _ = r.child.kill();
        }
    }
    *RUNNING.lock().map_err(|_| "busy")? = None;
    let out = read_outcome(&file);
    clear_files(&file);
    let _ = std::fs::remove_file(&file);
    Ok(out)
}

/// Stop: asks the running tool to close; ends it after 5 seconds if it has not.
pub fn stop() {
    if let Ok(mut g) = RUNNING.lock() {
        if let Some(r) = g.as_mut() {
            let _ = std::fs::write(with_ext(&r.file, ".stop"), "stop");
            if r.kill_at.is_none() {
                r.kill_at = Some(Instant::now() + Duration::from_secs(5));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(tool: &str, minutes: Option<u32>, action: Option<&str>, ids: Option<&[&str]>) -> Step {
        Step { tool: tool.into(), minutes, action: action.map(Into::into), ids: ids.map(|v| v.iter().map(|s| s.to_string()).collect()) }
    }

    #[test]
    fn steps_keep_only_their_own_values() {
        let s = check_step(&step("clicker", Some(10), Some("sleep"), Some(&["temp"]))).unwrap();
        assert_eq!(s, step("clicker", Some(10), None, None));
        assert_eq!(check_step(&step("backup", Some(3), None, None)).unwrap(), step("backup", None, None, None));
        let c = check_step(&step("cleaner", None, None, Some(&["temp", "trash", "temp"]))).unwrap();
        assert_eq!(c.ids.unwrap(), vec!["temp", "trash"]);
    }

    #[test]
    fn bad_steps_are_refused() {
        assert!(check_step(&step("clicker", Some(0), None, None)).is_err());
        assert!(check_step(&step("clicker", Some(601), None, None)).is_err());
        assert!(check_step(&step("awake", None, None, None)).is_err());
        assert!(check_step(&step("cleaner", None, None, Some(&["/etc"]))).is_err());
        assert!(check_step(&step("cleaner", None, None, Some(&[]))).is_err());
        assert!(check_step(&step("shutdown", Some(5), Some("rm -rf"), None)).is_err());
        assert!(check_step(&step("qr", None, None, None)).is_err());
    }

    #[test]
    fn shutdown_only_last_and_names_are_cleaned() {
        let sleep = step("shutdown", Some(60), Some("sleep"), None);
        let click = step("clicker", Some(10), None, None);
        let ok = check_chain(&Chain { name: "  Night\n ".into(), steps: vec![click.clone(), sleep.clone()] }).unwrap();
        assert_eq!(ok.name, "Night");
        assert!(check_chain(&Chain { name: "x".into(), steps: vec![sleep, click] }).is_err());
        assert!(check_chain(&Chain { name: " ".into(), steps: vec![step("backup", None, None, None)] }).is_err());
        assert!(check_chain(&Chain { name: "x".into(), steps: vec![] }).is_err());
    }

    #[test]
    fn params_for_the_tools() {
        assert_eq!(params(&step("shutdown", Some(60), Some("sleep"), None)), json!({ "action": "sleep", "minutes": 60 }));
        assert_eq!(params(&step("cleaner", None, None, Some(&["temp"]))), json!({ "ids": ["temp"] }));
        assert_eq!(params(&step("backup", None, None, None)), json!({}));
    }

    #[test]
    fn outcome_from_the_result_file() {
        let dir = std::env::temp_dir().join(format!("soffitta-hub-chain-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join(STEP_FILE);
        assert_eq!(read_outcome(&f), Outcome { ok: false, stop: true, summary: "closed".into() });
        std::fs::write(with_ext(&f, ".result"), r#"{"ok":true,"stop":false,"summary":"bytes:12"}"#).unwrap();
        assert_eq!(read_outcome(&f), Outcome { ok: true, stop: false, summary: "bytes:12".into() });
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A stand-in tool (a shell script) that answers like a real one, on Linux.
    #[cfg(target_os = "linux")]
    #[test]
    fn runs_a_tool_and_reads_its_answer() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("soffitta-hub-run-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("Soffitta-Awake.AppImage");
        std::fs::write(&exe, "#!/bin/sh\n[ \"$1\" = --chain ] || exit 1\ngrep -q '\"minutes\":5' \"$2\" || exit 1\nprintf '{\"ok\":true,\"stop\":false,\"summary\":\"fine\"}' > \"$2.result\"\n").unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        let out = run_tool(&dir, &exe, "Night", "el", &step("awake", Some(5), None, None)).unwrap();
        assert_eq!(out, Outcome { ok: true, stop: false, summary: "fine".into() });

        // A tool that never answers is asked to stop, then ended.
        std::fs::write(&exe, "#!/bin/sh\nsleep 30\n").unwrap();
        let t = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(600));
            stop();
        });
        let started = Instant::now();
        let out = run_tool(&dir, &exe, "Night", "el", &step("awake", Some(5), None, None)).unwrap();
        t.join().unwrap();
        assert!(out.stop && !out.ok);
        assert!(started.elapsed() < Duration::from_secs(10));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
