#!/usr/bin/env python3
"""Check that what soffitta.site offers really downloads, and matches its checksums.

Reads the live site (the English and the Greek homepage, and catalog.json, which Soffitta
Hub uses) and, for every download link in them:

  1. the release and the file exist on GitHub,
  2. the file is listed in that release's SHA256SUMS.txt, and GitHub's own SHA-256 of the
     uploaded file is the same as that line (and, for catalog.json, as its "sha256"),
  3. the link itself answers (a one-byte request, so nothing big is downloaded).

Files of releases that changed in the last FRESH_HOURS hours (default 30) are also downloaded
in full and hashed here, so a new release is checked byte by byte once. With FULL=1 every
linked file is downloaded and hashed.

The site is published a little after each release (GitHub Pages), so the script first waits,
up to WAIT_MINUTES (default 10), for the live homepage to carry the same download links as
index.html on main. If it never does, the live page is checked as it is and a warning says so.

Standard library only. Writes a table to $GITHUB_STEP_SUMMARY when set. Exit code 1 when
anything is wrong. Changes nothing.
"""
import hashlib
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request
from datetime import datetime, timedelta, timezone

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = os.environ.get("GITHUB_REPOSITORY", "koulaxizis/soffitta")
SITE = os.environ.get("SITE", "https://soffitta.site").rstrip("/")
TOKEN = os.environ.get("GITHUB_TOKEN", "")
FULL = os.environ.get("FULL", "") in ("1", "true", "yes")
FRESH_HOURS = float(os.environ.get("FRESH_HOURS", "30"))
WAIT_MINUTES = float(os.environ.get("WAIT_MINUTES", "10"))
UA = "soffitta-download-check"
LINK = re.compile(r"https://github\.com/" + re.escape(REPO) + r"/releases/download/([^/\"'\s]+)/([^\"'\s<>?#]+)")


def get(url, headers=None, timeout=60):
    h = {"User-Agent": UA}
    h.update(headers or {})
    return urllib.request.urlopen(urllib.request.Request(url, headers=h), timeout=timeout)


def text(url):
    # A query string so that the Pages cache returns the newest page.
    sep = "&" if "?" in url else "?"
    with get(f"{url}{sep}t={int(time.time())}", {"Cache-Control": "no-cache"}) as r:
        return r.read().decode("utf-8")


def api(path):
    h = {"Accept": "application/vnd.github+json"}
    if TOKEN:
        h["Authorization"] = f"Bearer {TOKEN}"
    with get(f"https://api.github.com/{path}", h) as r:
        return json.load(r)


def links(html):
    return sorted(set(LINK.findall(html)))


def live_pages():
    """The live homepages, once they show the same download links as index.html on main."""
    want = None
    path = os.path.join(ROOT, "index.html")
    if os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            want = links(f.read())
    deadline = time.time() + WAIT_MINUTES * 60
    while True:
        en = text(f"{SITE}/")
        if want is None or links(en) == want or time.time() > deadline:
            break
        print("The live homepage does not show main's download links yet; waiting 60 s.")
        time.sleep(60)
    note = None
    if want is not None and links(en) != want:
        note = f"After {WAIT_MINUTES:g} minutes the live homepage still differs from index.html on main; checked the live page as it is."
        print("::warning::" + note)
    return {"Homepage (EN)": en, "Homepage (EL)": text(f"{SITE}/el/")}, note


def catalog_files():
    """(tag, name, sha256) for every file catalog.json lists, current and earlier versions."""
    cat = json.loads(text(f"{SITE}/catalog.json"))
    out = []
    for t in cat.get("tools", []) + [cat.get("hub") or {}]:
        groups = [t.get("files") or {}] + [{o: e} for o, e in (t.get("earlier") or {}).items()]
        for g in groups:
            for entry in g.values():
                if not isinstance(entry, dict):
                    continue
                for e in [entry] + [x for x in entry.values() if isinstance(x, dict)]:
                    m = LINK.fullmatch(str(e.get("url", "")))
                    if m:
                        out.append((m.group(1), m.group(2), str(e.get("sha256", "")).lower()))
    return sorted(set(out))


_releases = {}


def release(tag):
    if tag not in _releases:
        try:
            rel = api(f"repos/{REPO}/releases/tags/{tag}")
        except urllib.error.HTTPError as e:
            if e.code != 404:
                raise
            _releases[tag] = None
        else:
            sums = {}
            asset = {a["name"]: a for a in rel.get("assets", [])}
            if "SHA256SUMS.txt" in asset:
                with get(asset["SHA256SUMS.txt"]["browser_download_url"]) as r:
                    for line in r.read().decode("utf-8").splitlines():
                        p = line.split()
                        if len(p) == 2:
                            sums[p[1].lstrip("*")] = p[0].lower()
            newest = max([rel.get("published_at") or ""] + [a.get("updated_at") or "" for a in asset.values()])
            _releases[tag] = {"assets": asset, "sums": sums, "changed": newest}
    return _releases[tag]


def fresh(rel):
    if FULL:
        return True
    try:
        t = datetime.strptime(rel["changed"], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
    except ValueError:
        return True
    return datetime.now(timezone.utc) - t < timedelta(hours=FRESH_HOURS)


def answers(url):
    try:
        with get(url, {"Range": "bytes=0-0"}, timeout=60) as r:
            return r.status in (200, 206), str(r.status)
    except urllib.error.HTTPError as e:
        return False, f"HTTP {e.code}"
    except OSError as e:
        return False, str(e)


def sha256_of(url):
    h = hashlib.sha256()
    with get(url, timeout=600) as r:
        for chunk in iter(lambda: r.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def main():
    pages, note = live_pages()
    where = {}
    for page, html in pages.items():
        for tag, name in links(html):
            where.setdefault((tag, name), []).append(page)
    cat_sha = {}
    for tag, name, sha in catalog_files():
        where.setdefault((tag, name), []).append("catalog.json")
        cat_sha[(tag, name)] = sha

    rows, bad = [], 0
    for (tag, name), seen in sorted(where.items()):
        url = f"https://github.com/{REPO}/releases/download/{tag}/{name}"
        problems, how = [], "GitHub's hash"
        rel = release(tag)
        if rel is None:
            problems.append("release missing")
        elif name not in rel["assets"]:
            problems.append("file missing from the release")
        else:
            listed = rel["sums"].get(name)
            digest = (rel["assets"][name].get("digest") or "").lower().removeprefix("sha256:")
            if not listed:
                problems.append("not in SHA256SUMS.txt")
            elif digest and digest != listed:
                problems.append("GitHub's SHA-256 differs from SHA256SUMS.txt")
            if (tag, name) in cat_sha and listed and cat_sha[(tag, name)] != listed:
                problems.append("catalog.json sha256 differs from SHA256SUMS.txt")
            ok, status = answers(url)
            if not ok:
                problems.append(f"link does not answer ({status})")
            elif listed and (fresh(rel) or not digest):
                how = "downloaded and hashed"
                try:
                    if sha256_of(url) != listed:
                        problems.append("downloaded file differs from SHA256SUMS.txt")
                except OSError as e:
                    problems.append(f"download failed ({e})")
        bad += bool(problems)
        rows.append((tag, name, ", ".join(sorted(set(seen))), "; ".join(problems) or "OK", how))
        print(f"{'FAIL' if problems else 'ok  '} {tag}/{name}: {'; '.join(problems) or how}")

    out = [f"## Download check: {len(rows) - bad} of {len(rows)} files OK", ""]
    if note:
        out += [f"> {note}", ""]
    out += ["| Release | File | Linked from | Result | Checked by |", "|---|---|---|---|---|"]
    rows.sort(key=lambda r: (r[3] == "OK", r[0], r[1]))
    out += [f"| {a} | {b} | {c} | {'✅ OK' if d == 'OK' else '❌ ' + d} | {e} |" for a, b, c, d, e in rows]
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as f:
            f.write("\n".join(out) + "\n")
    if not rows:
        print("::error::No download links found on the site.")
        return 1
    if bad:
        print(f"::error::{bad} of {len(rows)} download files have a problem; see the summary.")
        return 1
    print(f"All {len(rows)} download files OK.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
