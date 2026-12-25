#!/usr/bin/env python3
"""Write catalog.json, the list of tools that Soffitta Hub reads.

For every tool card on the homepage (<article class="tool" id="<app>"> in
index.html) it takes the name, description and icon in English and Greek, and
from GitHub's public release data the newest released version (tag
<app>-vX.Y.Z) with its files and their SHA-256 from SHA256SUMS.txt. Only
released versions are listed, so the Hub never offers a file that is not there
yet. When the newest release lacks a system's file (the Mac file can follow
later), "earlier" names that system's file in the newest older release, for
the site's download buttons. The changelog comes from the app's README.md (## Changelog) in English
and CHANGELOG.el.md in Greek. The Hub itself is listed under "hub", and the
command-line program (apps/cli, not a Hub tool) under "cli".

Standard library only. If GitHub cannot be read, catalog.json is left as it is
(exit 0). --offline builds from a saved releases file (tests).
"""
import datetime
import html
import json
import os
import re
import sys
import urllib.request

REPO = os.environ.get("GITHUB_REPOSITORY", "koulaxizis/soffitta")
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.environ.get("CATALOG_JSON", os.path.join(ROOT, "catalog.json"))
TAG = re.compile(r"^([a-z0-9]+)-v(\d+)\.(\d+)\.(\d+)$")
OS_OF = (("windows", re.compile(r"-windows-x64\.exe$")),
         ("macos", re.compile(r"-macos-universal\.zip$")),
         ("linux", re.compile(r"-linux-x86_64\.AppImage$")))
# The command-line program (apps/cli, tag cli-vX.Y.Z): archives, and Linux on arm64 too.
CLI_OS_OF = (("windows", re.compile(r"-windows-x64\.zip$")),
             ("macos", re.compile(r"-macos-universal\.zip$")),
             ("linux", re.compile(r"-linux-x86_64\.tar\.gz$")),
             ("linux-arm64", re.compile(r"-linux-arm64\.tar\.gz$")))


def get(url, accept="application/vnd.github+json"):
    req = urllib.request.Request(url, headers={"Accept": accept, "User-Agent": "soffitta-catalog"})
    tok = os.environ.get("GITHUB_TOKEN")
    if tok and url.startswith("https://api.github.com/"):
        req.add_header("Authorization", f"Bearer {tok}")
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read()


def releases():
    out, page = [], 1
    while True:
        batch = json.loads(get(f"https://api.github.com/repos/{REPO}/releases?per_page=100&page={page}"))
        out += batch
        if len(batch) < 100:
            return out
        page += 1


def text(fragment):
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", fragment))).strip()


def cards(index_html):
    """id -> {name, desc, icon} from the homepage's tool cards."""
    found = {}
    for m in re.finditer(r'<article class="tool" id="([a-z0-9]+)">(.*?)</article>', index_html, re.S):
        app, body = m.group(1), m.group(2)
        icon = re.search(r"<svg\b.*?</svg>", body, re.S)
        h3 = re.search(r"<h3>(.*?)</h3>", body, re.S).group(1)
        p = re.search(r"<p>(.*?)</p>", body, re.S).group(1)

        def lang(frag, code):
            s = re.search(rf'<span lang="{code}">(.*?)</span>', frag, re.S)
            return text(s.group(1)) if s else ""

        svg = icon.group(0) if icon else ""
        svg = re.sub(r'\s(class|aria-hidden)="[^"]*"', "", svg)
        if "xmlns=" not in svg:
            svg = svg.replace("<svg", '<svg xmlns="http://www.w3.org/2000/svg"', 1)
        found[app] = {
            "name": {"en": lang(h3, "en"), "el": lang(h3, "el")},
            "desc": {"en": lang(p, "en"), "el": lang(p, "el")},
            "icon": svg,
        }
    return found


def changelog(path):
    """[{version, date, items}] from '### 1.1.0 (2026-12-20)' headings and '- ' items."""
    try:
        src = open(path, encoding="utf-8").read()
    except OSError:
        return []
    if path.endswith("README.md"):
        m = re.search(r"^## Changelog\s*$(.*?)(?=^## |\Z)", src, re.S | re.M)
        src = m.group(1) if m else ""
    out = []
    for line in src.splitlines():
        h = re.match(r"^###\s+(\d+\.\d+\.\d+)\s*(?:\((\d{4}-\d{2}-\d{2})\))?", line)
        if h:
            out.append({"version": h.group(1), "date": h.group(2) or "", "items": []})
        elif out and line.startswith("- "):
            out[-1]["items"].append(line[2:].strip())
        elif out and out[-1]["items"] and line.startswith("  ") and line.strip():
            out[-1]["items"][-1] += " " + line.strip()
    return out


def sums(rel):
    asset = next((a for a in rel["assets"] if a["name"] == "SHA256SUMS.txt"), None)
    if not asset:
        return {}
    body = get(asset["browser_download_url"], "application/octet-stream").decode("utf-8", "replace")
    out = {}
    for line in body.splitlines():
        parts = line.strip().split()
        if len(parts) == 2 and re.fullmatch(r"[0-9a-f]{64}", parts[0]):
            out[parts[1].lstrip("*")] = parts[0]
    return out


def newest(rels):
    """app -> newest published release (not draft or prerelease)."""
    best = {}
    for r in rels:
        m = TAG.match(r.get("tag_name", ""))
        if not m or r.get("draft") or r.get("prerelease"):
            continue
        key = tuple(int(x) for x in m.group(2, 3, 4))
        if m.group(1) not in best or key > best[m.group(1)][0]:
            best[m.group(1)] = (key, r)
    return {app: r for app, (_, r) in best.items()}


def by_app(rels):
    """app -> its published releases, newest first."""
    out = {}
    for r in rels:
        m = TAG.match(r.get("tag_name", ""))
        if m and not r.get("draft") and not r.get("prerelease"):
            out.setdefault(m.group(1), []).append((tuple(int(x) for x in m.group(2, 3, 4)), r))
    return {app: [r for _, r in sorted(lst, key=lambda x: x[0], reverse=True)] for app, lst in out.items()}


def earlier(older, have, sums_of):
    """For each system the newest release lacks (its Mac file can come later, when GitHub had no
    macOS runner), the newest older release that has it: os -> {version, tag, name, size, sha256, url}.
    The site's download buttons for that system stay on it; the Hub ignores it."""
    out = {}
    for os_name, _ in OS_OF:
        if os_name in have:
            continue
        for rel in older:
            f = files(rel, sums_of(rel)).get(os_name)
            if f:
                out[os_name] = {"version": rel["tag_name"].split("-v", 1)[1], "tag": rel["tag_name"], **f}
                break
    return out


def files(rel, sha_of, os_of=OS_OF):
    out = {}
    for a in rel["assets"]:
        for os_name, pat in os_of:
            if pat.search(a["name"]) and a["name"] in sha_of:
                out[os_name] = {"name": a["name"], "size": a["size"], "sha256": sha_of[a["name"]],
                                "url": a["browser_download_url"]}
    return out


def build(rels, sums_of=sums):
    index_html = open(os.path.join(ROOT, "index.html"), encoding="utf-8").read()
    latest = newest(rels)
    every = by_app(rels)
    tools = []
    for app, card in cards(index_html).items():
        rel = latest.get(app)
        if not rel:
            continue
        f = files(rel, sums_of(rel))
        if not f:
            continue
        version = rel["tag_name"].split("-v", 1)[1]
        tools.append({
            "id": app,
            **card,
            "version": version,
            "date": (rel.get("published_at") or "")[:10],
            "tag": rel["tag_name"],
            "files": f,
            "changelog": {
                "en": changelog(os.path.join(ROOT, "apps", app, "README.md")),
                "el": changelog(os.path.join(ROOT, "apps", app, "CHANGELOG.el.md")),
            },
            "source": f"https://github.com/{REPO}/tree/main/apps/{app}",
        })
        back = earlier(every.get(app, [])[1:], f, sums_of)
        if back:
            tools[-1]["earlier"] = back
    cat = {"schema": 1, "repo": REPO, "tools": tools}
    hub = latest.get("hub")
    if hub:
        cat["hub"] = {
            "version": hub["tag_name"].split("-v", 1)[1],
            "date": (hub.get("published_at") or "")[:10],
            "tag": hub["tag_name"],
            "files": files(hub, sums_of(hub)),
            "changelog": {
                "en": changelog(os.path.join(ROOT, "apps", "hub", "README.md")),
                "el": changelog(os.path.join(ROOT, "apps", "hub", "CHANGELOG.el.md")),
            },
        }
    cli = latest.get("cli")
    if cli:
        cat["cli"] = {
            "version": cli["tag_name"].split("-v", 1)[1],
            "date": (cli.get("published_at") or "")[:10],
            "tag": cli["tag_name"],
            "files": files(cli, sums_of(cli), CLI_OS_OF),
            "changelog": {
                "en": changelog(os.path.join(ROOT, "apps", "cli", "README.md")),
                "el": changelog(os.path.join(ROOT, "apps", "cli", "CHANGELOG.el.md")),
            },
        }
    return cat


def main():
    args = sys.argv[1:]
    try:
        if args[:1] == ["--offline"]:
            data = json.load(open(args[1], encoding="utf-8"))
            cat = build(data["releases"], lambda r: data["sums"].get(r["tag_name"], {}))
        else:
            cat = build(releases())
    except Exception as e:  # network or GitHub trouble: keep the old catalog
        print(f"Could not build the catalog: {e}", file=sys.stderr)
        return 0
    try:
        old = json.load(open(OUT, encoding="utf-8"))
    except (OSError, ValueError):
        old = {}
    old.pop("generated", None)
    if old == cat:
        print("catalog.json unchanged")
        return 0
    cat["generated"] = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    with open(OUT, "w", encoding="utf-8") as fh:
        json.dump(cat, fh, ensure_ascii=False, indent=1)
        fh.write("\n")
    print(f"catalog.json: {len(cat['tools'])} tools" + (f", hub {cat['hub']['version']}" if "hub" in cat else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main())
