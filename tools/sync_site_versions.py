#!/usr/bin/env python3
"""Point the site at what is really published.

Reads catalog.json (written just before by build_catalog.py from the published
GitHub releases) and, for every tool and the Hub, sets the version and the
download links in index.html, llms.txt and README.md (also of the command-line
program, "cli") to the newest *published*
release. So a tool's download buttons stay on its last release until the new
one exists, and move on by themselves once it is out: a pull request that
raises a tool's version does not need to touch these files.

Standard library only. Changes nothing when catalog.json is missing or a tool
has no release yet.
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
V = r"\d+\.\d+\.\d+"


def published(catalog):
    out = {}
    extra = [dict(catalog.get(k) or {}, id=k) for k in ("hub", "cli")]
    for t in catalog.get("tools", []) + extra:
        if t.get("id") and re.fullmatch(V, str(t.get("version", ""))):
            out[t["id"]] = t["version"]
    return out


def links(text, app, v):
    text = re.sub(rf"(releases/download/{app}-v){V}(/Soffitta-[A-Za-z]+-){V}(-)", rf"\g<1>{v}\g<2>{v}\g<3>", text)
    return re.sub(rf"(releases/tag/{app}-v){V}\b", rf"\g<1>{v}", text)


def index_html(text, app, v):
    text = links(text, app, v)
    # The card's visible version.
    text = re.sub(
        rf'(<article class="tool[^"]*" id="{app}">.*?<span class="ver">){V}(</span>)',
        rf"\g<1>{v}\g<2>", text, count=1, flags=re.S)
    # The structured data (JSON-LD) entry of this tool.
    return re.sub(
        rf'("@id": "https://soffitta\.site/#{app}",[^{{}}]*?"softwareVersion": "){V}(")',
        rf"\g<1>{v}\g<2>", text, count=1, flags=re.S)


def llms(text, app, v):
    text = links(text, app, v)
    return re.sub(rf"(\[[^\]\n]+? ){V}(\]\(https://soffitta\.site/#{app}\))", rf"\g<1>{v}\g<2>", text)


def readme(text, app, v):
    return re.sub(rf"(\[apps/{app}\]\(apps/{app}\) \| ){V}( \|)", rf"\g<1>{v}\g<2>", text)


def main():
    path = os.path.join(ROOT, "catalog.json")
    if not os.path.exists(path):
        return 0
    with open(path, encoding="utf-8") as f:
        versions = published(json.load(f))
    for name, fix in (("index.html", index_html), ("llms.txt", llms), ("README.md", readme)):
        p = os.path.join(ROOT, name)
        with open(p, encoding="utf-8") as f:
            old = f.read()
        new = old
        for app, v in sorted(versions.items()):
            new = fix(new, app, v)
        if new != old:
            with open(p, "w", encoding="utf-8") as f:
                f.write(new)
            print(f"{name}: updated")
    return 0


if __name__ == "__main__":
    sys.exit(main())
