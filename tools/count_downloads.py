#!/usr/bin/env python3
"""Count Soffitta downloads from GitHub's public release data (no analytics).

Sums download_count of every release asset except checksum files, per tool
(tag <tool>-vX.Y.Z), and writes downloads.json for the site. A ledger keeps
the highest count seen per asset id, so a deleted release never lowers a total.
Standard library only. Exit 0 without changes if GitHub cannot be read.
"""
import json, os, re, sys, urllib.request, datetime

REPO = os.environ.get("GITHUB_REPOSITORY", "koulaxizis/soffitta")
OUT = os.environ.get("DOWNLOADS_JSON", "downloads.json")
TAG = re.compile(r"^([a-z0-9]+)-v\d+\.\d+\.\d+$")


def fetch(page):
    req = urllib.request.Request(
        f"https://api.github.com/repos/{REPO}/releases?per_page=100&page={page}",
        headers={"Accept": "application/vnd.github+json", "User-Agent": "soffitta-downloads"},
    )
    tok = os.environ.get("GITHUB_TOKEN")
    if tok:
        req.add_header("Authorization", f"Bearer {tok}")
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def main():
    try:
        old = json.load(open(OUT, encoding="utf-8"))
    except (OSError, ValueError):
        old = {}
    ledger = dict(old.get("ledger", {}))
    try:
        page, releases = 1, []
        while True:
            batch = fetch(page)
            releases += batch
            if len(batch) < 100:
                break
            page += 1
    except Exception as e:  # network or API error: keep the old file
        print(f"GitHub not readable ({e}); downloads.json left as it is")
        return 0
    for rel in releases:
        m = TAG.match(rel.get("tag_name", ""))
        if not m or rel.get("draft"):
            continue
        for a in rel.get("assets", []):
            name = a["name"].lower()
            if name.startswith("sha256sums") or name.endswith((".sha256", ".sig", ".txt")):
                continue
            key = str(a["id"])
            prev = ledger.get(key, {}).get("n", 0)
            ledger[key] = {"tool": m.group(1), "n": max(prev, int(a.get("download_count", 0)))}
    tools = {}
    for v in ledger.values():
        tools[v["tool"]] = tools.get(v["tool"], 0) + v["n"]
    total = sum(tools.values())
    if total == old.get("total") and tools == old.get("tools"):
        print(f"No change ({total})")
        return 0
    data = {
        "total": total,
        "tools": dict(sorted(tools.items())),
        "updated": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%MZ"),
        "note": "GitHub release download counts, checksum files left out. No analytics.",
        "ledger": dict(sorted(ledger.items())),
    }
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(f"Total {total}: {tools}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
