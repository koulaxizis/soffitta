#!/usr/bin/env python3
"""Release rounds with one Approve (.github/workflows/release-round.yml and mac-later.yml).

A tool is every workflow under .github/workflows that calls app.yml (its "with:" gives app,
file and title), kind "app". A tool's version is "version" in apps/<app>/src-tauri/tauri.conf.json,
its tag "<app>-v<version>". The command line program (apps/cli, built by cli.yml) is the one tool of
kind "cli": version from apps/cli/Cargo.toml, tag cli-v<version>, files .zip / .tar.gz, and its
Linux arm64 file must pass too. A round builds every tool whose tag does not exist yet, all in one run, and
publishes them after one Approve from Chris (the "release" environment).

Modes (first argument):

  plan      Which tools this round builds. Writes the outputs tools (JSON list for the build
            matrix), count and publish (true only for a push to main, or a manual run on main
            with dry_run false). A pull request or a manual dry run with nothing new builds
            DRY_RUN_TOOL (default "check") so that the workflow itself gets tested; TOOLS
            (comma list) picks tools for a manual run.
  decide    After the builds: which tools can be published. Windows and Linux must have passed.
            The macOS build may be missing only when GitHub cancelled it before it started a
            step (no Mac was free): the release then goes out without it and mac-later.yml adds
            it. A Mac build that started and failed keeps that tool out. One failed tool never
            holds back the others. Writes outputs publish_tools (JSON) and publish_count, and the
            table Chris sees on the run page before his Approve.
  publish   After the Approve: for each tool of PUBLISH_TOOLS, the GitHub Release with its files
            from DIST (one folder per build artifact) and SHA256SUMS.txt. A tag or release that
            exists already is never overwritten (a re-run of this same run may add what is
            missing to a release it made itself, at this commit). Errors in one tool do not stop
            the others; the step fails at the end if any tool failed.
  mac-find  The releases made by an approved round (their notes carry MARK) of the last MAC_DAYS days (default 14) that still lack their Mac file,
            newest per tool, at most MAC_MAX (default 3). A tag whose Mac build already failed
            MAC_FAILS times (default 2) in mac-later.yml is left alone. ONLY_TAG (manual run) takes
            that one release only; mac-later.yml then adds its file only after Chris's Approve. Output tools (JSON).
  mac-add   Adds each built Mac file of MAC_TOOLS to its release and rewrites SHA256SUMS.txt.
            Never replaces a file the release has.

Standard library and the gh CLI (publish, mac-add). Needs GITHUB_TOKEN / GH_TOKEN.
"""
import datetime
import glob
import hashlib
import json
import os
import re
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = os.environ.get("GITHUB_REPOSITORY", "koulaxizis/soffitta")
TOKEN = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN", "")
SERVER = os.environ.get("GITHUB_SERVER_URL", "https://github.com")
OSES = {"app": ("linux", "windows", "macos"), "cli": ("linux", "linux-arm64", "windows", "macos")}
# Files that must be there before a release goes out (the Mac file may follow later).
NEEDED = {"app": ("-windows-x64.exe", ".AppImage"),
          "cli": ("-windows-x64.zip", "-linux-x86_64.tar.gz", "-linux-arm64.tar.gz")}
OS_NAMES = {"linux": "Linux", "linux-arm64": "Linux arm64", "windows": "Windows"}
MAC_SUFFIX = "-macos-universal.zip"
NOTES = {
    "app": ("Portable builds: Windows .exe, Linux .AppImage, macOS .app (zip). No installer, no account, "
            "no tracking. Check files with SHA256SUMS.txt."),
    "cli": ("Command line program `soffitta`: Windows x64 (zip), Linux x86_64 and arm64 (tar.gz, static), "
            "macOS universal (zip). No installer, no account, no tracking. Check files with SHA256SUMS.txt."),
}
LATER_TEXT = (" The macOS file follows as soon as GitHub has a Mac free to build it; until then, "
              "the previous release has it.")
MARK = "Approved in release round"  # only such releases get a late Mac file (mac-later.yml)
JOB_RE = re.compile(r"build \(([a-z0-9_-]+), (linux-arm64|linux|windows|macos)\)(?: (\S+))?$")
CLI = {"app": "cli", "file": "CLI", "title": "Command line", "workflow": "cli.yml", "kind": "cli"}


def kind(t):
    return t.get("kind", "app")


# ---------------------------------------------------------------- GitHub API

def api(path):
    req = urllib.request.Request(
        f"https://api.github.com/{path}",
        headers={
            "Accept": "application/vnd.github+json",
            "Authorization": f"Bearer {TOKEN}",
            "User-Agent": "soffitta-release-round",
        },
    )
    with urllib.request.urlopen(req, timeout=60) as r:
        body = r.read()
    return json.loads(body) if body else {}


def pages(path, key=None, limit=20):
    """All items of a list endpoint (per_page=100&page=N; --paginate can stop early)."""
    out, page = [], 1
    sep = "&" if "?" in path else "?"
    while True:
        data = api(f"{path}{sep}per_page=100&page={page}")
        items = data[key] if key else data
        out += items
        if len(items) < 100 or page >= limit:
            return out
        page += 1


def output(**kv):
    path = os.environ.get("GITHUB_OUTPUT")
    lines = [f"{k}={v}" for k, v in kv.items()]
    if path:
        with open(path, "a", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")
    for line in lines:
        print(line)


def summary(text):
    path = os.environ.get("GITHUB_STEP_SUMMARY")
    if path:
        with open(path, "a", encoding="utf-8") as f:
            f.write(text + "\n")
    print(text)


# ---------------------------------------------------------------- tools and versions

def registry(root=ROOT):
    """Tools from the workflows that call app.yml, plus the command line program:
    [{app, file, title, workflow, kind}], by app."""
    tools = []
    for path in sorted(glob.glob(os.path.join(root, ".github", "workflows", "*.yml"))):
        with open(path, encoding="utf-8") as f:
            text = f.read()
        if "uses: ./.github/workflows/app.yml" not in text:
            continue
        vals = {}
        for key in ("app", "file", "title"):
            m = re.search(rf"^\s+{key}:\s*(.+?)\s*$", text.split("uses: ./.github/workflows/app.yml", 1)[1], re.M)
            if m:
                vals[key] = m.group(1).strip("'\"")
        if len(vals) == 3 and re.fullmatch(r"[a-z0-9_-]+", vals["app"]):
            vals["workflow"] = os.path.basename(path)
            vals["kind"] = "app"
            tools.append(vals)
    if os.path.isfile(os.path.join(root, "apps", "cli", "Cargo.toml")) and \
            os.path.isfile(os.path.join(root, ".github", "workflows", "cli.yml")):
        tools.append(dict(CLI))
    return sorted(tools, key=lambda t: t["app"])


def version_of(app, root=ROOT):
    if app == "cli":
        with open(os.path.join(root, "apps", "cli", "Cargo.toml"), encoding="utf-8") as f:
            text = f.read()
        pkg = text.split("[package]", 1)[1].split("\n[", 1)[0]
        return re.search(r'^version\s*=\s*"([^"]+)"', pkg, re.M).group(1)
    with open(os.path.join(root, "apps", app, "src-tauri", "tauri.conf.json"), encoding="utf-8") as f:
        return json.load(f)["version"]


def vkey(v):
    return tuple(int(x) if x.isdigit() else 0 for x in re.split(r"[.-]", v))


def last_version(app, tags):
    vs = [t[len(app) + 2:] for t in tags if t.startswith(f"{app}-v")]
    vs = [v for v in vs if re.fullmatch(r"\d+\.\d+\.\d+", v)]
    return max(vs, key=vkey) if vs else ""


def plan(tools, versions, tags, event, ref, dry_run, wanted, dry_tool="check"):
    """Returns (tools to build, each with version/tag/previous, publish flag)."""
    on_main = ref == "refs/heads/main"
    publish = on_main and (event == "push" or (event == "workflow_dispatch" and not dry_run))
    out = []
    for t in tools:
        v = versions[t["app"]]
        tag = f"{t['app']}-v{v}"
        new = tag not in tags
        if wanted:
            if t["app"] not in wanted:
                continue
        elif not new:
            continue
        out.append(dict(t, version=v, tag=tag, previous=last_version(t["app"], tags), new=new))
    if publish:
        out = [t for t in out if t["new"]]
    elif not out:
        out = [dict(t, version=versions[t["app"]], tag=f"{t['app']}-v{versions[t['app']]}",
                    previous=last_version(t["app"], tags), new=False)
               for t in tools if t["app"] == dry_tool][:1]
    return out, publish and bool(out)


def all_tags():
    # matching-refs answers with every tag at once (it ignores per_page).
    return {r["ref"][len("refs/tags/"):] for r in api(f"repos/{REPO}/git/matching-refs/tags")}


def plan_mode():
    tools = registry()
    versions = {t["app"]: version_of(t["app"]) for t in tools}
    wanted = {x.strip() for x in os.environ.get("TOOLS", "").split(",") if x.strip()}
    chosen, publish = plan(
        tools, versions, all_tags(), os.environ.get("GITHUB_EVENT_NAME", ""),
        os.environ.get("GITHUB_REF", ""), os.environ.get("DRY_RUN", "") == "true", wanted,
        os.environ.get("DRY_RUN_TOOL", "check"),
    )
    matrix = [{k: t[k] for k in ("app", "file", "title")} for t in chosen if kind(t) == "app"]
    with open("round-plan.json", "w", encoding="utf-8") as f:
        json.dump(chosen, f)
    cli = any(kind(t) == "cli" for t in chosen)
    output(tools=json.dumps(matrix), count=len(chosen), app_count=len(matrix), cli=str(cli).lower(),
           publish=str(publish).lower())
    if not chosen:
        summary("Κανένα εργαλείο με νέα έκδοση: αυτός ο γύρος δεν φτιάχνει τίποτα.")
    else:
        mode = "Μετά τα builds περιμένει το Approve σου." if publish else "Dry run: μόνο builds, δεν δημοσιεύεται τίποτα."
        summary(f"### Γύρος εκδόσεων: {len(chosen)} εργαλεία\n\n{mode}\n\n"
                + ", ".join(f"{t['title']} {t['version']}" for t in chosen))
    return 0


# ---------------------------------------------------------------- decide

def job_states(jobs):
    """{app: {os: (conclusion, steps)}} from the jobs of this run."""
    out = {}
    for j in jobs:
        m = JOB_RE.search(j.get("name", ""))
        if m:
            out.setdefault(m.group(1), {})[m.group(2)] = (j.get("conclusion"), len(j.get("steps") or []))
    return out


def decide(chosen, states):
    """Returns (publish list, kept out as (tool, reason))."""
    ok, out = [], []
    for t in chosen:
        s = states.get(t["app"], {})
        bad = [o for o in OSES[kind(t)] if o != "macos" and (s.get(o) or (None, 0))[0] != "success"]
        if bad:
            out.append((t, " και ".join(OS_NAMES[b] for b in bad) + " build απέτυχε"))
            continue
        mac, steps = s.get("macos") or (None, 0)
        if mac == "success":
            ok.append(dict(t, mac=True))
        elif mac == "cancelled" and steps == 0:
            ok.append(dict(t, mac=False))
        else:
            out.append((t, f"macOS build απέτυχε ({mac or 'λείπει'})"))
    return ok, out


def first_change(app, version, root=ROOT):
    path = os.path.join(root, "apps", app, "CHANGELOG.el.md")
    try:
        with open(path, encoding="utf-8") as f:
            text = f.read()
    except OSError:
        return ""
    m = re.search(rf"^### {re.escape(version)}\b.*?\n(.*?)(?=^### |\Z)", text, re.M | re.S)
    if not m:
        return ""
    for line in m.group(1).splitlines():
        if line.startswith("- "):
            line = re.sub(r"\*\*|`", "", line[2:]).strip()
            return line if len(line) <= 140 else line[:139].rstrip() + "…"
    return ""


def decide_table(ok, out, publish):
    lines = []
    if publish:
        lines.append("## Περιμένει το Approve σου\n\nReview deployments → τικ στο release → Approve and deploy. "
                     "Reject ή καμία απάντηση: δεν βγαίνει τίποτα.\n")
    else:
        lines.append("## Dry run: δεν δημοσιεύεται τίποτα\n")
    if ok:
        lines.append("### Θα βγουν\n\n| Εργαλείο | Έκδοση | Αρχεία |\n|---|---|---|")
        for t in ok:
            files = "Win ✓ Linux ✓ " + ("arm64 ✓ " if kind(t) == "cli" else "") + ("Mac ✓" if t["mac"] else "Mac αργότερα")
            prev = f"{t['previous']} → " if t.get("previous") else ""
            lines.append(f"| {t['title']} | {prev}{t['version']} | {files} |")
        lines.append("")
    if out:
        lines.append("### Δεν βγαίνει σε αυτόν τον γύρο\n\n| Εργαλείο | Γιατί |\n|---|---|")
        for t, why in out:
            lines.append(f"| {t['title']} {t['version']} | {why} |")
        lines.append("")
    notes = [(t, first_change(t["app"], t["version"])) for t in ok]
    notes = [(t, n) for t, n in notes if n]
    if notes:
        lines.append("### Τι αλλάζει\n")
        lines += [f"- **{t['title']}**: {n}" for t, n in notes]
    return "\n".join(lines)


def decide_mode():
    with open("round-plan.json", encoding="utf-8") as f:
        chosen = json.load(f)
    run = os.environ["GITHUB_RUN_ID"]
    jobs = pages(f"repos/{REPO}/actions/runs/{run}/jobs?filter=latest", "jobs")
    ok, out = decide(chosen, job_states(jobs))
    publish = os.environ.get("PUBLISH", "") == "true"
    summary(decide_table(ok, out, publish and bool(ok)))
    with open("round-publish.json", "w", encoding="utf-8") as f:
        json.dump(ok, f)
    output(publish_tools=json.dumps(ok), publish_count=len(ok),
           names=", ".join(f"{t['title']} {t['version']}" for t in ok))
    return 0


# ---------------------------------------------------------------- publish

def gh(*args, check=True):
    r = subprocess.run(["gh", *args, "--repo", REPO], capture_output=True, text=True)
    if check and r.returncode != 0:
        raise RuntimeError(f"gh {args[0]} {args[1] if len(args) > 1 else ''}: {r.stderr.strip()[:300]}")
    return r


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def tool_files(dist, app, k="app"):
    files = []
    for o in OSES[k]:
        files += sorted(glob.glob(os.path.join(dist, f"{app}-{o}", "*")))
    return [f for f in files if os.path.isfile(f) and os.path.basename(f) != "SHA256SUMS.txt"]


def sums_text(files):
    return "".join(f"{sha256(p)}  {os.path.basename(p)}\n" for p in files)


def tag_commit(tag):
    r = subprocess.run(["git", "ls-remote", "origin", f"refs/tags/{tag}^{{}}", f"refs/tags/{tag}"],
                       capture_output=True, text=True)
    lines = [l.split("\t") for l in r.stdout.splitlines() if "\t" in l]
    peeled = [s for s, ref in lines if ref.endswith("^{}")]
    return (peeled or [s for s, _ in lines] or [""])[0]


def release_assets(tag):
    r = gh("release", "view", tag, "--json", "assets", "--jq", ".assets[].name", check=False)
    if r.returncode != 0:
        return None
    return [x for x in r.stdout.splitlines() if x]


def publish_one(t, dist, sha, attempt, work):
    tag = t["tag"]
    files = tool_files(dist, t["app"], kind(t))
    if not all(any(f.endswith(n) for f in files) for n in NEEDED[kind(t)]):
        raise RuntimeError("τα αρχεία Windows ή Linux λείπουν από τα artifacts")
    have = release_assets(tag)
    at = tag_commit(tag)
    if have is None and not at:
        os.makedirs(work, exist_ok=True)
        sums = os.path.join(work, "SHA256SUMS.txt")
        with open(sums, "w", encoding="utf-8") as f:
            f.write(sums_text(files))
        mac = any(f.endswith(MAC_SUFFIX) for f in files)
        run = f"{SERVER}/{REPO}/actions/runs/{os.environ.get('GITHUB_RUN_ID', '')}"
        gh("release", "create", tag, *files, sums, "--target", sha,
           "--title", f"{t['title']} {t['version']}", "--notes", f"{NOTES[kind(t)]}{'' if mac else LATER_TEXT}\n\n{MARK}: {run}")
        return "δημοσιεύτηκε" + ("" if mac else " (ο Mac ακολουθεί)")
    if attempt > 1 and at == sha and have is not None:
        missing = [f for f in files if os.path.basename(f) not in have]
        if not missing:
            return "υπήρχε ήδη από προηγούμενη προσπάθεια αυτού του run"
        add_files(t, tag, missing, work)
        return "συμπληρώθηκε από προηγούμενη προσπάθεια"
    raise RuntimeError(f"το {tag} υπάρχει ήδη (tag {at[:7] or 'κανένα'}): δεν ξαναδημοσιεύεται")


def add_files(t, tag, missing, work):
    os.makedirs(work, exist_ok=True)
    gh("release", "download", tag, "--pattern", "SHA256SUMS.txt", "--dir", work, "--clobber")
    sums = os.path.join(work, "SHA256SUMS.txt")
    with open(sums, encoding="utf-8") as f:
        old = f.read()
    names = {line.split("  ", 1)[1].strip() for line in old.splitlines() if "  " in line}
    new = old if old.endswith("\n") or not old else old + "\n"
    for f in missing:
        if os.path.basename(f) not in names:
            new += f"{sha256(f)}  {os.path.basename(f)}\n"
    with open(sums, "w", encoding="utf-8") as f:
        f.write(new)
    gh("release", "upload", tag, *missing)
    gh("release", "upload", tag, sums, "--clobber")
    if MAC_SUFFIX in new:
        body = gh("release", "view", tag, "--json", "body", "--jq", ".body").stdout
        mark = [line for line in body.splitlines() if line.startswith(MARK)]
        gh("release", "edit", tag, "--notes", NOTES[kind(t)] + ("\n\n" + mark[0] if mark else ""))


def publish_mode():
    tools = json.loads(os.environ.get("PUBLISH_TOOLS", "[]"))
    dist = os.environ.get("DIST", "dist")
    sha = os.environ["GITHUB_SHA"]
    attempt = int(os.environ.get("GITHUB_RUN_ATTEMPT", "1"))
    rows, failed = [], 0
    for t in tools:
        try:
            msg = publish_one(t, dist, sha, attempt, os.path.join("work", t["app"]))
        except Exception as e:  # one tool must not hold back the others
            msg, failed = f"ΑΠΕΤΥΧΕ: {e}", failed + 1
            print(f"::error::{t['tag']}: {e}")
        rows.append(f"| {t['title']} {t['version']} | {msg} |")
    summary("### Δημοσίευση\n\n| Εργαλείο | Αποτέλεσμα |\n|---|---|\n" + "\n".join(rows))
    return 1 if failed else 0


# ---------------------------------------------------------------- late Mac files

def parse_time(s):
    return datetime.datetime.strptime(s, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=datetime.timezone.utc)


def mac_failures(runs_jobs):
    """{tag: number of failed Mac builds} from the jobs of earlier mac-later runs."""
    out = {}
    for jobs in runs_jobs:
        for j in jobs:
            m = JOB_RE.search(j.get("name", ""))
            if m and m.group(2) == "macos" and m.group(3) and j.get("conclusion") in ("failure", "timed_out"):
                out[m.group(3)] = out.get(m.group(3), 0) + 1
    return out


def mac_find(tools, releases, fails, now, days=14, max_fails=2, max_n=3, only_tag=""):
    """only_tag: a manual run for one named release; no MARK or age needed, as the workflow then
    adds the file only after Chris's Approve in the "release" environment."""
    if only_tag:
        releases = [r for r in releases if r.get("tag_name") == only_tag]
        days, max_fails = 3650, 10 ** 6
    since = now - datetime.timedelta(days=days)
    by_app = {t["app"]: t for t in tools}
    newest = {}
    for r in releases:
        if r.get("draft") or not r.get("published_at"):
            continue
        m = re.fullmatch(r"([a-z0-9_-]+)-v(\d+\.\d+\.\d+)", r.get("tag_name", ""))
        if not m or m.group(1) not in by_app:
            continue
        app = m.group(1)
        if app not in newest or vkey(m.group(2)) > vkey(newest[app][1]):
            newest[app] = (r, m.group(2))
    out = []
    for app, (r, v) in sorted(newest.items(), key=lambda x: x[1][0]["published_at"]):
        names = [a.get("name", "") for a in r.get("assets") or []]
        if any(n.endswith(MAC_SUFFIX) for n in names):
            continue
        if MARK not in (r.get("body") or "") and not only_tag:
            continue  # not published by an approved round: its Mac file needs Chris's own yes
        if parse_time(r["published_at"]) < since or fails.get(r["tag_name"], 0) >= max_fails:
            continue
        t = by_app[app]
        out.append({"app": app, "file": t["file"], "title": t["title"], "tag": r["tag_name"], "version": v,
                    "kind": kind(t)})
    return out[:max_n]


def mac_find_mode():
    tools = registry()
    releases = pages(f"repos/{REPO}/releases", limit=5)
    runs = pages(f"repos/{REPO}/actions/workflows/mac-later.yml/runs?status=failure", "workflow_runs", limit=1)[:30]
    fails = mac_failures(pages(f"repos/{REPO}/actions/runs/{r['id']}/jobs", "jobs", limit=1) for r in runs)
    found = mac_find(tools, releases, fails, datetime.datetime.now(datetime.timezone.utc),
                     int(os.environ.get("MAC_DAYS", "14")), int(os.environ.get("MAC_FAILS", "2")),
                     int(os.environ.get("MAC_MAX", "3")), os.environ.get("ONLY_TAG", "").strip())
    apps = [t for t in found if t["kind"] == "app"]
    cli = [t["tag"] for t in found if t["kind"] == "cli"]
    output(tools=json.dumps(apps), all=json.dumps(found), count=len(found), app_count=len(apps),
           cli_tag=(cli[0] if cli else ""))
    summary("Releases χωρίς αρχείο Mac: " + (", ".join(t["tag"] for t in found) or "κανένα"))
    return 0


def mac_files(dist, t):
    """The built Mac file of tool t. download-artifact puts each artifact in its own folder, but
    when a run has only one artifact it unpacks it straight into dist (seen 2026-12-26)."""
    files = glob.glob(os.path.join(dist, f"{t['app']}-macos", f"*{MAC_SUFFIX}"))
    name = f"Soffitta-{t['file']}-{t['version']}{MAC_SUFFIX}"
    files += [f for f in glob.glob(os.path.join(dist, name)) if f not in files]
    return sorted(files)


def mac_add_mode():
    tools = json.loads(os.environ.get("MAC_TOOLS", "[]"))
    dist = os.environ.get("DIST", "dist")
    failed = 0
    for t in tools:
        files = mac_files(dist, t)
        if not files:
            print(f"{t['tag']}: no Mac file built this time; the next run tries again.")
            continue
        try:
            have = release_assets(t["tag"]) or []
            missing = [f for f in files if os.path.basename(f) not in have]
            if missing:
                add_files(t, t["tag"], missing, os.path.join("work", t["app"]))
                summary(f"{t['tag']}: προστέθηκε το αρχείο Mac.")
        except Exception as e:
            failed += 1
            print(f"::error::{t['tag']}: {e}")
    return 1 if failed else 0


def main(argv):
    modes = {"plan": plan_mode, "decide": decide_mode, "publish": publish_mode,
             "mac-find": mac_find_mode, "mac-add": mac_add_mode}
    mode = argv[1] if len(argv) > 1 else ""
    if mode not in modes:
        print("usage: release_round.py " + " | ".join(modes))
        return 2
    return modes[mode]()


if __name__ == "__main__":
    sys.exit(main(sys.argv))
