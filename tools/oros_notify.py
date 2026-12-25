#!/usr/bin/env python3
"""Short notices from GitHub to orOS (workflow .github/workflows/oros-notify.yml).

Three kinds of notice, each a POST of JSON {"text", "event", "url"} (at most 4 KB) to the
address in the repo secret OROS_WEBHOOK_URL. "text" starts with "[Soffitta] " and says in
Greek what happened, with a link. Each kind opens with its own fixed words, so that an orOS
rule can tell them apart:

  "[Soffitta] Νέο issue #12: <title> <link>"                  event "issue"
  "[Soffitta] Νέες εκδόσεις (3): A 1.3.0, B 1.2.1 … <link>"   event "release"
  "[Soffitta] Αποτυχία build στο main: A, B <link>"           event "failure"
  "[Soffitta] Περιμένει Approve: A 1.3.0, B 1.2.1 <link>"     event "approve"

Modes (first argument):

  issue   reads the "issues: opened" event from $GITHUB_EVENT_PATH and writes the message to
          OUT_DIR/issue.json (default ./oros-out). Sends nothing; "send" does.
  approve written by release-round.yml when a round waits for Chris's Approve: the tools and
          versions from $NAMES, with the link to the run page where the Approve is given (the
          GitHub mobile app does not show it, so the link is for the browser). Writes
          OUT_DIR/approve.json; "send" sends it.
  round   runs after a "Release round" run from a push to main finished (workflow_run).
          Since the one-Approve releases, a round is that one run. Nothing is sent until every
          such run of the commit has finished; then one release summary (the
          releases published from that commit in the last 48 hours that were not announced
          yet) and one failure notice (every run with a failed job). A macOS
          build that GitHub cancelled because no Mac was free is not a failure (mac-later.yml
          adds the file later), and neither is a round replaced by a newer one. What was sent is kept in
          STATE_FILE (default oros-state/state.json; the workflow keeps it as an Actions cache
          per commit), so a re-run such as a late Mac build sends nothing twice, and a release
          that comes later in the same round is announced alone. Prints changed=1 when the
          state file changed and has to be saved.
  send    POSTs a message file. Without OROS_WEBHOOK_URL it says so in one line and exits 0
          (nothing is marked as sent). The address is never printed.

Titles and names come from the public repo, so they are untrusted: they are read from the event
file or the API (never put into shell code), stripped of control characters, cut short, and the
JSON is written by json.dumps.

Standard library only. "round" needs GITHUB_TOKEN with actions: read and contents: read.
"""
import datetime
import hashlib
import json
import os
import re
import sys
import urllib.error
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = os.environ.get("GITHUB_REPOSITORY", "koulaxizis/soffitta")
TOKEN = os.environ.get("GITHUB_TOKEN", "")
OUT_DIR = os.environ.get("OUT_DIR", "oros-out")
MAX_BYTES = 4096
PREFIX = "[Soffitta] "
RELEASE_WINDOW_HOURS = 48
SENT = -1  # send(): -1 sent, 0 skipped (no address), 1 error
FAILED = ("failure", "timed_out", "startup_failure")


# ---------------------------------------------------------------- GitHub API

def api(path):
    req = urllib.request.Request(
        f"https://api.github.com/{path}",
        headers={
            "Accept": "application/vnd.github+json",
            "Authorization": f"Bearer {TOKEN}",
            "User-Agent": "soffitta-oros-notify",
        },
    )
    with urllib.request.urlopen(req, timeout=60) as r:
        body = r.read()
    return json.loads(body) if body else {}


def pages(path, key):
    """All items of a list endpoint (per_page=100&page=N; --paginate can stop early)."""
    out, page = [], 1
    sep = "&" if "?" in path else "?"
    while True:
        data = api(f"{path}{sep}per_page=100&page={page}")
        items = data[key] if key else data
        out += items
        if len(items) < 100 or page >= 10:
            return out
        page += 1


# ---------------------------------------------------------------- text helpers

def clean(s, limit=200):
    """One line of untrusted text: no control characters, collapsed spaces, at most limit."""
    s = re.sub(r"[\x00-\x1f\x7f\u2028\u2029]", " ", str(s or ""))
    s = re.sub(r"\s+", " ", s).strip()
    return s if len(s) <= limit else s[: limit - 1].rstrip() + "…"


def payload(event, text, url):
    """JSON bytes of at most MAX_BYTES; the text is shortened (never the link) to fit."""
    body = {"text": f"{text} {url}", "event": event, "url": url}
    data = json.dumps(body, ensure_ascii=False).encode("utf-8")
    while len(data) > MAX_BYTES and len(text) > len(PREFIX) + 20:
        over = len(data) - MAX_BYTES
        keep = max(len(PREFIX) + 20, len(text) - max(over, 20) - 1)
        text = text[:keep].rstrip() + "…"
        body["text"] = f"{text} {url}"
        data = json.dumps(body, ensure_ascii=False).encode("utf-8")
    return data


def write(name, data):
    os.makedirs(OUT_DIR, exist_ok=True)
    path = os.path.join(OUT_DIR, name)
    with open(path, "wb") as f:
        f.write(data)
    return path


def output(**kv):
    lines = [f"{k}={v}" for k, v in kv.items()]
    path = os.environ.get("GITHUB_OUTPUT")
    if path:
        with open(path, "a", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")
    for line in lines:
        print(line)


# ---------------------------------------------------------------- messages

def issue_message(event):
    issue = event.get("issue") or {}
    number = int(issue.get("number") or 0)
    url = f"https://github.com/{REPO}/issues/{number}"
    text = f"{PREFIX}Νέο issue #{number}: «{clean(issue.get('title'))}»"
    return payload("issue", text, url)


def release_message(releases):
    """releases: list of (title, url), oldest first."""
    if len(releases) == 1:
        url = releases[0][1]
    else:
        url = f"https://github.com/{REPO}/releases"
    names = ", ".join(clean(t, 60) for t, _ in releases)
    text = f"{PREFIX}Νέες εκδόσεις ({len(releases)}): {names}"
    return payload("release", text, url)


def approve_message(names, url):
    text = f"{PREFIX}Περιμένει Approve: {clean(names, 1500)}"
    return payload("approve", text, url)


def failure_message(failed):
    """failed: list of (workflow name, run url)."""
    if len(failed) == 1:
        url = failed[0][1]
    else:
        url = f"https://github.com/{REPO}/actions"
    names = ", ".join(clean(n, 60) for n, _ in failed)
    text = f"{PREFIX}Αποτυχία build στο main: {names}"
    return payload("failure", text, url)


# ---------------------------------------------------------------- round logic

ROUND_WORKFLOWS = {".github/workflows/release-round.yml"}


def tool_workflow_paths():
    """The runs that make releases (a late Mac file is no new release, so mac-later is not here)."""
    return set(ROUND_WORKFLOWS)


def parse_time(s):
    return datetime.datetime.strptime(s, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=datetime.timezone.utc)


def run_failed(jobs):
    """True when a job failed for real. Cancelled jobs (no Mac free, or a newer push) do not count."""
    return any(j.get("conclusion") in FAILED for j in jobs)


def plan_round(sha, runs, jobs_of, releases, now, state):
    """Decide the round of one commit.

    runs: workflow runs of that commit (already only tool workflows, push, main).
    jobs_of: run id -> jobs of its latest attempt.
    releases: all releases of the repo.
    state: {"releases": [tags sent], "failures": [keys sent]} from earlier runs of this round.
    Returns None while the round is still running, else (new releases as (tag, title, url),
    failed tools as (name, url), failure key or "").
    """
    if not runs or any(r["status"] != "completed" for r in runs):
        return None
    failed, key_parts = [], []
    for r in sorted(runs, key=lambda r: r["name"]):
        if r.get("conclusion") in ("success", "skipped", "neutral"):
            continue
        if run_failed(jobs_of(r["id"])):
            failed.append((r["name"], r["html_url"]))
            key_parts.append(f"{r['id']}.{r.get('run_attempt', 1)}")
    fkey = hashlib.sha256(",".join(key_parts).encode()).hexdigest()[:16] if failed else ""
    if fkey in state.get("failures", []):
        failed, fkey = [], ""
    since = now - datetime.timedelta(hours=RELEASE_WINDOW_HOURS)
    sent = set(state.get("releases", []))
    rel = [
        x for x in releases
        if x.get("target_commitish") == sha and not x.get("draft") and not x.get("prerelease")
        and x.get("published_at") and parse_time(x["published_at"]) >= since
        and x.get("tag_name") not in sent
    ]
    rel.sort(key=lambda x: x["published_at"])
    rel_list = [(x["tag_name"], x.get("name") or x["tag_name"], x["html_url"]) for x in rel]
    return rel_list, failed, fkey


def load_state(path):
    try:
        with open(path, encoding="utf-8") as f:
            st = json.load(f)
        return {"releases": list(st.get("releases", [])), "failures": list(st.get("failures", []))}
    except (OSError, ValueError, AttributeError):
        return {"releases": [], "failures": []}


def round_mode():
    with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as f:
        event = json.load(f)
    wr = event.get("workflow_run") or {}
    sha = wr.get("head_sha", "")
    if not re.fullmatch(r"[0-9a-f]{40}", sha):
        print("No commit in the event; nothing to do.")
        output(changed=0)
        return 0
    state_path = os.environ.get("STATE_FILE", "oros-state/state.json")
    state = load_state(state_path)
    tools = tool_workflow_paths()
    runs = [
        r for r in pages(f"repos/{REPO}/actions/runs?head_sha={sha}&branch=main&event=push", "workflow_runs")
        if r.get("path") in tools
    ]
    releases = pages(f"repos/{REPO}/releases", None)
    plan = plan_round(
        sha, runs,
        lambda rid: api(f"repos/{REPO}/actions/runs/{rid}/jobs?filter=latest&per_page=100")["jobs"],
        releases, datetime.datetime.now(datetime.timezone.utc), state,
    )
    if plan is None:
        print(f"Round {sha[:7]}: {len(runs)} tool run(s), not all finished yet; the last one decides.")
        output(changed=0)
        return 0
    rel, failed, fkey = plan
    print(f"Round {sha[:7]}: {len(runs)} tool run(s) finished; {len(rel)} release(s) and "
          f"{len(failed)} failed tool(s) not announced yet.")
    changed, rc = False, 0
    if rel:
        r = send(write("release.json", release_message([(t, u) for _, t, u in rel])))
        if r == SENT:
            state["releases"] += [tag for tag, _, _ in rel]
            changed = True
        rc = rc or (r if r > 0 else 0)
    if failed:
        r = send(write("failure.json", failure_message(failed)))
        if r == SENT:
            state["failures"].append(fkey)
            changed = True
        rc = rc or (r if r > 0 else 0)
    if changed:
        os.makedirs(os.path.dirname(state_path) or ".", exist_ok=True)
        with open(state_path, "w", encoding="utf-8") as f:
            json.dump(state, f)
    output(changed=int(changed))
    return rc


# ---------------------------------------------------------------- send

def send(path):
    url = os.environ.get("OROS_WEBHOOK_URL", "").strip()
    if not url:
        print("OROS_WEBHOOK_URL is not set; nothing sent.")
        return 0
    with open(path, "rb") as f:
        data = f.read()
    if len(data) > MAX_BYTES:
        print(f"::error::Message is {len(data)} bytes, over {MAX_BYTES}; not sent.")
        return 1
    req = urllib.request.Request(
        url, data=data, method="POST",
        headers={"Content-Type": "application/json; charset=utf-8", "User-Agent": "soffitta-oros-notify"},
    )
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            code = r.status
    except urllib.error.HTTPError as e:
        code = e.code
    except Exception as e:  # the address must not reach the log, so only the kind of error
        print(f"::error::orOS did not answer ({type(e).__name__}).")
        return 1
    if 200 <= code < 300:
        print(f"Sent to orOS ({code}).")
        return SENT
    print(f"::error::orOS answered {code}.")
    return 1


def main(argv):
    mode = argv[1] if len(argv) > 1 else ""
    if mode == "issue":
        with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as f:
            event = json.load(f)
        print("Issue message written to", write("issue.json", issue_message(event)))
        return 0
    if mode == "approve":
        url = f"{os.environ.get('GITHUB_SERVER_URL', 'https://github.com')}/{REPO}/actions/runs/{os.environ.get('GITHUB_RUN_ID', '')}"
        print("Approve message written to", write("approve.json", approve_message(os.environ.get("NAMES", ""), url)))
        return 0
    if mode == "round":
        return round_mode()
    if mode == "send" and len(argv) > 2:
        return max(send(argv[2]), 0)
    print("usage: oros_notify.py issue | approve | round | send FILE")
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
