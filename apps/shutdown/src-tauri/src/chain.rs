//! Soffitta chain step: the same file in every tool that can be a step of a Hub chain
//! (keep the copies identical).
//!
//! The Hub starts the tool as `<tool> --chain <folder>/soffitta-chain-<n>.json`. That file holds
//! {"v":1,"name":"<chain name>","lang":"el"|"en","params":{...}}. The page asks for it with
//! `chain_step`, does the step with its own checked code, and ends it with `chain_done`, which
//! writes `<file>.result` ({"ok","stop","summary"}) and closes the tool. When the Hub's Stop is
//! pressed it creates `<file>.stop`; the tool then writes a "stopped" result and closes.
//! A tool that ends without a result (its window was closed) counts as stopped.
//!
//! Started without --chain, nothing here does anything and the tool works as always.
//! A tool whose step brings its own values (minutes, categories) calls `active()` in its
//! save_settings and saves nothing meanwhile, so those values never replace the person's own.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

const STEP_MAX: u64 = 64 * 1024;
const SUMMARY_MAX: usize = 200;

pub struct Step {
    file: PathBuf,
    name: String,
    lang: String,
    params: Value,
}

static STEP: OnceLock<Option<Step>> = OnceLock::new();

/// The step file named after --chain, if its name and contents are what the Hub writes.
fn parse_args(args: &[String]) -> Option<Step> {
    let i = args.iter().position(|a| a == "--chain")?;
    let file = PathBuf::from(args.get(i + 1)?);
    let name = file.file_name()?.to_str()?;
    if !file.is_absolute() || !name.starts_with("soffitta-chain-") || !name.ends_with(".json") {
        return None;
    }
    if std::fs::metadata(&file).ok()?.len() > STEP_MAX {
        return None;
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&file).ok()?).ok()?;
    parse_step(file, &v)
}

fn parse_step(file: PathBuf, v: &Value) -> Option<Step> {
    if v["v"].as_u64() != Some(1) || !v["params"].is_object() {
        return None;
    }
    let name: String = v["name"].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(60).collect();
    let lang = if v["lang"].as_str() == Some("en") { "en" } else { "el" };
    Some(Step { file, name, lang: lang.into(), params: v["params"].clone() })
}

fn step() -> Option<&'static Step> {
    STEP.get_or_init(|| parse_args(&std::env::args().collect::<Vec<_>>())).as_ref()
}

/// True while the tool runs as a chain step (then its settings are not saved).
#[allow(dead_code)] // a tool whose step has no values of its own does not need it
pub fn active() -> bool {
    step().is_some()
}

fn with_ext(file: &Path, ext: &str) -> PathBuf {
    let mut s = file.as_os_str().to_owned();
    s.push(ext);
    PathBuf::from(s)
}

fn write_result(file: &Path, ok: bool, stop: bool, summary: &str) {
    let summary: String = summary.chars().filter(|c| !c.is_control()).take(SUMMARY_MAX).collect();
    let text = json!({ "ok": ok, "stop": stop, "summary": summary }).to_string();
    let target = with_ext(file, ".result");
    let tmp = with_ext(file, ".result.tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, &target);
    }
}

/// Call from setup: watches for the Hub's Stop while this is a chain step.
pub fn setup(app: &tauri::AppHandle) {
    let Some(s) = step() else { return };
    let stop = with_ext(&s.file, ".stop");
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(400));
        if stop.exists() {
            write_result(&s.file, false, true, "stopped");
            app.exit(0);
            return;
        }
    });
}

/// The step for the page: {"name","lang","params"}, or nothing when the tool was opened by hand.
#[tauri::command]
pub fn chain_step() -> Option<Value> {
    step().map(|s| json!({ "name": s.name, "lang": s.lang, "params": s.params }))
}

/// Ends the step: ok = done, stop = the whole chain should stop. Closes the tool.
#[tauri::command]
pub fn chain_done(app: tauri::AppHandle, ok: bool, stop: bool, summary: String) {
    if let Some(s) = step() {
        write_result(&s.file, ok, stop, &summary);
        app.exit(0);
    }
}

#[cfg(test)]
mod chain_tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn no_flag_means_no_step() {
        assert!(parse_args(&args(&["tool"])).is_none());
        assert!(parse_args(&args(&["tool", "--chain"])).is_none());
    }

    #[test]
    fn only_hub_step_files_are_read() {
        let dir = std::env::temp_dir().join(format!("soffitta-chain-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let good = dir.join("soffitta-chain-1.json");
        std::fs::write(&good, r#"{"v":1,"name":"Night\u0007","lang":"en","params":{"minutes":5}}"#).unwrap();
        let bad = dir.join("other.json");
        std::fs::write(&bad, r#"{"v":1,"params":{}}"#).unwrap();
        let s = parse_args(&args(&["tool", "--chain", good.to_str().unwrap()])).unwrap();
        assert_eq!(s.name, "Night");
        assert_eq!(s.lang, "en");
        assert_eq!(s.params["minutes"], 5);
        assert!(parse_args(&args(&["tool", "--chain", bad.to_str().unwrap()])).is_none());
        assert!(parse_args(&args(&["tool", "--chain", "soffitta-chain-1.json"])).is_none());
        write_result(&good, true, false, "done\nfine");
        let r: Value = serde_json::from_str(&std::fs::read_to_string(with_ext(&good, ".result")).unwrap()).unwrap();
        assert_eq!(r, json!({ "ok": true, "stop": false, "summary": "donefine" }));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn step_needs_version_and_params() {
        assert!(parse_step(PathBuf::from("/x"), &json!({ "v": 2, "params": {} })).is_none());
        assert!(parse_step(PathBuf::from("/x"), &json!({ "v": 1 })).is_none());
        let s = parse_step(PathBuf::from("/x"), &json!({ "v": 1, "lang": "fr", "params": {} })).unwrap();
        assert_eq!(s.lang, "el");
    }
}
