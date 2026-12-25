#!/usr/bin/env python3
"""Re-run macOS builds that GitHub cancelled because no Mac was free.

For every tool workflow (the ones that use .github/workflows/app.yml) it looks at the newest
run on main from a push, the kind that publishes releases. It re-runs that run's macOS build,
and with it the release job that adds the Mac file to the release, only when all of these hold:

  - the run has finished;
  - the macOS build was cancelled before it started a single step (it waited for a Mac and
    never got one). A Mac build that started and then failed or was stopped is a code or
    build problem, and is left alone;
  - the Windows and Linux builds passed (otherwise the release would not go out anyway);
  - the release of that version does not already have its Mac file;
  - the run has had fewer than MAX_ATTEMPTS attempts (default 4), so one run is not retried
    for ever.

Mac runners are scarce, so at most MAX_QUEUED (default 3) macOS builds are waiting or running
in the whole repository after this script: when that many are already there, it re-runs
nothing. The oldest runs go first. DRY_RUN=1 only lists what it would re-run.

Standard library only. Needs GITHUB_TOKEN with actions: write. Writes a short table to
$GITHUB_STEP_SUMMARY when set.
"""
import base64
import glob
import json
import os
import re
import sys
import urllib.error
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = os.environ.get("GITHUB_REPOSITORY", "koulaxizis/soffitta")
TOKEN = os.environ.get("GITHUB_TOKEN", "")
DRY_RUN = os.environ.get("DRY_RUN", "") in ("1", "true", "yes")
MAX_ATTEMPTS = int(os.environ.get("MAX_ATTEMPTS", "4"))
MAX_QUEUED = int(os.environ.get("MAX_QUEUED", "3"))


def api(path, method="GET"):
    req = urllib.request.Request(
        f"https://api.github.com/{path}",
        method=method,
        headers={
            "Accept": "application/vnd.github+json",
            "Authorization": f"Bearer {TOKEN}",
            "User-Agent": "soffitta-mac-retry",
        },
    )
    with urllib.request.urlopen(req, timeout=60) as r:
        body = r.read()
    return json.loads(body) if body else {}


def tool_workflows():
    out = []
    for path in sorted(glob.glob(os.path.join(ROOT, ".github", "workflows", "*.yml"))):
        with open(path, encoding="utf-8") as f:
            src = f.read()
            # Tool workflows, and the command-line program's own (cli.yml, same job names).
            if "uses: ./.github/workflows/app.yml" in src or os.path.basename(path) == "cli.yml":
                out.append(os.path.basename(path))
    return out


def jobs(run_id):
    return api(f"repos/{REPO}/actions/runs/{run_id}/jobs?filter=latest&per_page=100")["jobs"]


def build(js, os_name):
    for j in js:
        if j["name"].endswith(f", {os_name})") and "build (" in j["name"]:
            return j
    return None


def macs_waiting_or_running():
    n = 0
    for status in ("queued", "in_progress", "waiting"):
        page = 1
        while True:
            runs = api(f"repos/{REPO}/actions/runs?status={status}&per_page=100&page={page}")["workflow_runs"]
            for run in runs:
                m = build(jobs(run["id"]), "macos")
                if m and m["status"] != "completed":
                    n += 1
            if len(runs) < 100:
                break
            page += 1
    return n


def version_at(sha, app):
    try:
        f = api(f"repos/{REPO}/contents/apps/{app}/src-tauri/tauri.conf.json?ref={sha}")
    except urllib.error.HTTPError:
        return None
    return json.loads(base64.b64decode(f["content"]).decode("utf-8")).get("version")


def release_has_mac(tag):
    try:
        rel = api(f"repos/{REPO}/releases/tags/{tag}")
    except urllib.error.HTTPError as e:
        if e.code == 404:
            return False
        raise
    return any(a["name"].endswith("-macos-universal.zip") for a in rel.get("assets", []))


def reason_to_skip(run, js, app):
    """None when the run's macOS build should be re-run, else why not."""
    mac = build(js, "macos")
    if run["status"] != "completed":
        return "run not finished"
    if not mac:
        return "no macOS build"
    if mac["conclusion"] != "cancelled" or len(mac.get("steps") or []) != 0:
        if mac["conclusion"] in ("success", "skipped"):
            return f"macOS build {mac['conclusion']}"
        return f"macOS build {mac['conclusion']} after it started: left alone"
    if any((build(js, o) or {}).get("conclusion") != "success" for o in ("linux", "windows")):
        return "Windows or Linux did not pass"
    if run["run_attempt"] >= MAX_ATTEMPTS:
        return f"already {run['run_attempt']} attempts"
    version = version_at(run["head_sha"], app) if app else None
    if version and release_has_mac(f"{app}-v{version}"):
        return f"{app}-v{version} already has its Mac file"
    return None


def main():
    if not TOKEN:
        print("::error::GITHUB_TOKEN is not set.")
        return 1
    candidates, rows = [], []
    for wf in tool_workflows():
        with open(os.path.join(ROOT, ".github", "workflows", wf), encoding="utf-8") as f:
            src = f.read()
        # The tool folder, as the workflow passes it to app.yml ("app: shutdown").
        m = re.search(r"^\s+app:[ \t]*([\w-]+)[ \t]*$", src, re.M)
        app = m.group(1) if m else None
        runs = api(f"repos/{REPO}/actions/workflows/{wf}/runs?branch=main&event=push&per_page=1")["workflow_runs"]
        if not runs:
            continue
        run = runs[0]
        js = jobs(run["id"]) if run["status"] == "completed" else []
        mac = build(js, "macos")
        why = reason_to_skip(run, js, app)
        if why:
            print(f"skip {wf}: {why}")
            if mac and mac.get("conclusion") == "cancelled":
                rows.append((wf, run["html_url"], why))
            continue
        candidates.append((run["created_at"], wf, run, mac))

    room = MAX_QUEUED - macs_waiting_or_running()
    print(f"{len(candidates)} cancelled macOS build(s) to retry; room for {max(room, 0)} now.")
    for _, wf, run, mac in sorted(candidates, key=lambda c: c[0]):
        if room <= 0:
            rows.append((wf, run["html_url"], "waiting: enough Mac builds are queued already"))
            continue
        if DRY_RUN:
            rows.append((wf, run["html_url"], "would re-run (dry run)"))
        else:
            api(f"repos/{REPO}/actions/jobs/{mac['id']}/rerun", method="POST")
            rows.append((wf, run["html_url"], f"re-run (attempt {run['run_attempt'] + 1})"))
        print(f"{'would re-run' if DRY_RUN else 're-ran'} the macOS build of {wf}: {run['html_url']}")
        room -= 1

    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        lines = ["## Cancelled macOS builds", ""]
        if rows:
            lines += ["| Workflow | Run | What happened |", "|---|---|---|"]
            lines += [f"| {a} | [run]({b}) | {c} |" for a, b, c in rows]
        else:
            lines.append("None: nothing to re-run.")
        with open(summary, "a", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
