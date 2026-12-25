#!/usr/bin/env python3
"""Write the homepage's «What's new» list from catalog.json.

Only published versions count: for each tool (and the Hub) it takes the
changelog entries up to the version in catalog.json, which build_catalog.py
reads from the published GitHub releases. Entries of the same day and version
for many tools (a round of updates) become one line. The newest three lines go
between the news markers in index.html, in English and Greek.

Standard library only. Changes nothing when catalog.json is missing.
"""
import html
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
START = "<!-- news:start"
END = "<!-- news:end -->"
LINES = 3
MONTHS = {
    "en": ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
    "el": ["Ιαν", "Φεβ", "Μαρ", "Απρ", "Μαΐ", "Ιουν", "Ιουλ", "Αυγ", "Σεπ", "Οκτ", "Νοε", "Δεκ"],
}


def ver(v):
    return tuple(int(x) for x in v.split("."))


def plain(text):
    text = re.sub(r"\*\*(.*?)\*\*", r"\1", text)
    text = re.sub(r"`(.*?)`", r"\1", text)
    text = re.sub(r"\[(.*?)\]\(.*?\)", r"\1", text)
    text = text.strip()
    # The first sentence is enough for one line.
    m = re.match(r"(.+?[.;:!?·])(\s|$)", text)
    return (m.group(1) if m else text).rstrip(".;:·")


def entries(catalog):
    tools = list(catalog.get("tools", []))
    hub = catalog.get("hub")
    if hub:
        tools.append(dict(hub, id="hub", name={"en": "Soffitta Hub", "el": "Soffitta Hub"}))
    out = []
    for t in tools:
        if not re.fullmatch(r"\d+\.\d+\.\d+", str(t.get("version", ""))):
            continue
        log = t.get("changelog") or {}
        for lang in ("en", "el"):
            for e in log.get(lang, []):
                if not re.fullmatch(r"\d+\.\d+\.\d+", str(e.get("version", ""))) or ver(e["version"]) > ver(t["version"]):
                    continue
                out.append((e.get("date", ""), e["version"], t["id"], lang, t["name"][lang] if isinstance(t.get("name"), dict) else t["id"], e.get("items") or []))
    return out


def lines(catalog):
    groups = {}
    for date, v, tid, lang, name, items in entries(catalog):
        g = groups.setdefault((date, v), {})
        g.setdefault(tid, {})[lang] = (name, items)
    rows = []
    for (date, v), tools in sorted(groups.items(), key=lambda kv: (kv[0][0], ver(kv[0][1])), reverse=True):
        if not date:
            continue
        if len(tools) >= 4:
            n = len(tools)
            text = {"en": (f"{n} tools to {v}", "a round of small improvements"),
                    "el": (f"{n} εργαλεία στην {v}", "ένας γύρος μικρών βελτιώσεων")}
            # When most tools share the same first change (a round done for all), name it.
            for lang in ("en", "el"):
                firsts = [plain(x[lang][1][0]) for x in tools.values() if lang in x and x[lang][1]]
                if firsts:
                    best = max(set(firsts), key=firsts.count)
                    if firsts.count(best) * 2 >= len(firsts):
                        text[lang] = (text[lang][0], best)
            if v == "1.0.0":
                text = {"en": (f"{n} new tools", "first versions"), "el": (f"{n} νέα εργαλεία", "πρώτες εκδόσεις")}
            rows.append((date, text))
        else:
            for tid, by_lang in sorted(tools.items()):
                text = {}
                for lang in ("en", "el"):
                    name, items = by_lang.get(lang) or by_lang.get("en") or next(iter(by_lang.values()))
                    first = plain(items[0]) if items else ""
                    text[lang] = (f"{name} {v}", first)
                rows.append((date, text))
        if len(rows) >= LINES:
            break
    return rows[:LINES]


def day(date, lang):
    y, m, d = date.split("-")
    return f"{int(d)} {MONTHS[lang][int(m) - 1]}"


def render(rows):
    out = ['<ul class="news">']
    for date, text in rows:
        out.append(
            "  <li>"
            + "".join(f'<time datetime="{date}" lang="{l}">{day(date, l)}</time>' for l in ("en", "el"))
            + "<p>"
            + "".join(f'<span lang="{l}"><b>{html.escape(text[l][0])}</b>'
                      + (f" · {html.escape(text[l][1])}" if text[l][1] else "") + "</span>" for l in ("en", "el"))
            + "</p></li>")
    out.append("</ul>")
    out.append('<p class="meta"><a href="https://github.com/koulaxizis/soffitta/releases"><span lang="en">All releases and changes</span><span lang="el">Όλες οι εκδόσεις και οι αλλαγές</span></a> · <a href="/whatsnew/en.xml" lang="en" type="application/rss+xml">RSS feed</a><a href="/whatsnew/el.xml" lang="el" type="application/rss+xml">RSS feed</a></p>')
    return "\n".join(out)


def main():
    cat_path = os.path.join(ROOT, "catalog.json")
    if not os.path.exists(cat_path):
        print("No catalog.json: nothing to do")
        return 0
    with open(cat_path, encoding="utf-8") as f:
        catalog = json.load(f)
    rows = lines(catalog)
    if not rows:
        print("No published entries: nothing to do")
        return 0
    path = os.path.join(ROOT, "index.html")
    with open(path, encoding="utf-8") as f:
        text = f.read()
    a = text.find(START)
    b = text.find(END)
    if a < 0 or b < a:
        print("No news markers in index.html", file=sys.stderr)
        return 1
    a = text.index("-->", a) + 3
    new = text[:a] + "\n" + render(rows) + "\n" + text[b:]
    if new != text:
        with open(path, "w", encoding="utf-8") as f:
            f.write(new)
        print("index.html: news updated")
    else:
        print("index.html: news unchanged")
    return 0


if __name__ == "__main__":
    sys.exit(main())
