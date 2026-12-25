#!/usr/bin/env python3
"""Write the site's RSS feeds, whatsnew/el.xml (Greek) and whatsnew/en.xml, from catalog.json.

Only published versions count, as in build_news.py: catalog.json holds the
versions of the published GitHub releases, and changelog entries above them are
left out, so a version waiting for its release round is never announced.

One item per release: the entries of the same day and version (one tool, or a
round of many tools) become one item. Its guid, soffitta-<date>-<version>, never
changes and is never reused. The Greek feed follows FEEDS-1 of the koulaxizis.gr
updates (RSS 2.0, UTF-8, stable guid, only news a visitor notices).

Standard library only. Changes nothing when catalog.json is missing.
"""
import html
import json
import os
import re
import sys
from datetime import datetime, timezone
from email.utils import format_datetime

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from build_news import entries, plain, ver  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ITEMS = 20
SITE = "https://soffitta.site"
RELEASES = "https://github.com/koulaxizis/soffitta/releases"
TEXT = {
    "el": {
        "title": "Soffitta: Τι νέο",
        "home": SITE + "/el/",
        "desc": "Οι νέες εκδόσεις των εργαλείων Soffitta, μικρών δωρεάν εφαρμογών για Windows, Linux και macOS: "
                "νέα εργαλεία, νέες δυνατότητες και διορθώσεις, από τις σημειώσεις έκδοσης.",
        "many": "{n} εργαλεία στην {v}",
        "new": "{n} νέα εργαλεία",
        "first": "πρώτες εκδόσεις",
        "round": "ένας γύρος μικρών βελτιώσεων",
        "footer": "Δωρεάν, φορητά, χωρίς λογαριασμό και χωρίς παρακολούθηση. Λήψεις: ",
    },
    "en": {
        "title": "Soffitta: What's new",
        "home": SITE + "/",
        "desc": "New versions of the Soffitta tools, small free apps for Windows, Linux and macOS: "
                "new tools, new features and fixes, from the release notes.",
        "many": "{n} tools to {v}",
        "new": "{n} new tools",
        "first": "first versions",
        "round": "a round of small improvements",
        "footer": "Free, portable, no account and no tracking. Downloads: ",
    },
}


def inline(text):
    """The changelog's small Markdown (bold, code, links) as escaped HTML."""
    out = html.escape(text.strip(), quote=False)
    out = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", out)
    out = re.sub(r"`(.+?)`", r"<code>\1</code>", out)
    out = re.sub(r"\[(.+?)\]\((https?://[^\s)]+)\)", r'<a href="\2">\1</a>', out)
    return out


def short(text, limit=110):
    if len(text) <= limit:
        return text
    cut = text[:limit].rsplit(" ", 1)[0].rstrip(",;:·")
    return cut + "…"


def groups(catalog, lang):
    """{(date, version): {tool id: (name, items, tag)}} for one language, published only."""
    tags = {t["id"]: t.get("tag") for t in catalog.get("tools", [])}
    hub = catalog.get("hub") or {}
    tags["hub"] = hub.get("tag")
    out = {}
    for date, v, tid, l, name, items in entries(catalog):
        if l != lang or not date:
            continue
        out.setdefault((date, v), {})[tid] = (name, items, tags.get(tid))
    return out


def item(date, v, tools, lang):
    t = TEXT[lang]
    n = len(tools)
    if n == 1:
        tid, (name, items, tag) = next(iter(tools.items()))
        first = plain(items[0]) if items else ""
        head = name if name.startswith("Soffitta") else f"Soffitta {name}"
        title = f"{head} {v}" + (f": {short(first)}" if first else "")
        link = f"{RELEASES}/tag/{tid}-v{v}" if tid != "hub" else f"{RELEASES}/tag/hub-v{v}"
    else:
        if v == "1.0.0":
            what = t["first"]
            head = t["new"].format(n=n)
        else:
            firsts = [plain(x[1][0]) for x in tools.values() if x[1]]
            best = max(set(firsts), key=firsts.count) if firsts else ""
            what = best if best and firsts.count(best) * 2 >= len(firsts) else t["round"]
            head = t["many"].format(n=n, v=v)
        title = f"Soffitta: {head}: {short(what)}"
        link = t["home"]
    body = ["<ul>"]
    for tid, (name, items, tag) in sorted(tools.items(), key=lambda kv: kv[1][0].lower()):
        text = " ".join(inline(x) for x in items)
        body.append(f"<li><strong>{html.escape(name)} {v}</strong>" + (f": {text}" if text else "") + "</li>")
    body.append("</ul>")
    body.append(f'<p>{html.escape(t["footer"])}<a href="{t["home"]}">{t["home"]}</a></p>')
    when = datetime.strptime(date, "%Y-%m-%d").replace(hour=12, tzinfo=timezone.utc)
    return {
        "title": title,
        "link": link,
        "guid": f"soffitta-{date}-{v}",
        "date": when,
        "html": "".join(body),
    }


def rss(catalog, lang):
    t = TEXT[lang]
    g = groups(catalog, lang)
    keys = sorted(g, key=lambda k: (k[0], ver(k[1])), reverse=True)[:ITEMS]
    items = [item(d, v, g[(d, v)], lang) for d, v in keys]
    try:
        built = datetime.strptime(catalog.get("generated", ""), "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
    except ValueError:
        built = items[0]["date"] if items else datetime(2026, 12, 19, tzinfo=timezone.utc)
    self_url = f"{SITE}/whatsnew/{lang}.xml"
    e = lambda s: html.escape(s, quote=True)  # noqa: E731
    out = ['<?xml version="1.0" encoding="UTF-8"?>',
           '<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom">',
           "  <channel>",
           f"    <title>{e(t['title'])}</title>",
           f"    <link>{t['home']}</link>",
           f"    <description>{e(t['desc'])}</description>",
           f"    <language>{lang}</language>",
           f"    <lastBuildDate>{format_datetime(built)}</lastBuildDate>",
           f'    <atom:link href="{self_url}" rel="self" type="application/rss+xml"/>',
           "    <image>",
           f"      <url>{SITE}/og-image.png</url>",
           f"      <title>{e(t['title'])}</title>",
           f"      <link>{t['home']}</link>",
           "    </image>"]
    for it in items:
        out += ["    <item>",
                f"      <title>{e(it['title'])}</title>",
                f"      <link>{e(it['link'])}</link>",
                f'      <guid isPermaLink="false">{it["guid"]}</guid>',
                f"      <pubDate>{format_datetime(it['date'])}</pubDate>",
                f"      <description>{e(it['html'])}</description>",
                "    </item>"]
    out += ["  </channel>", "</rss>", ""]
    return "\n".join(out)


def main():
    cat_path = os.path.join(ROOT, "catalog.json")
    if not os.path.exists(cat_path):
        print("No catalog.json: nothing to do")
        return 0
    with open(cat_path, encoding="utf-8") as f:
        catalog = json.load(f)
    os.makedirs(os.path.join(ROOT, "whatsnew"), exist_ok=True)
    for lang in ("el", "en"):
        path = os.path.join(ROOT, "whatsnew", f"{lang}.xml")
        new = rss(catalog, lang)
        old = open(path, encoding="utf-8").read() if os.path.exists(path) else ""
        if new != old:
            with open(path, "w", encoding="utf-8") as f:
                f.write(new)
            print(f"whatsnew/{lang}.xml: updated")
        else:
            print(f"whatsnew/{lang}.xml: unchanged")
    return 0


if __name__ == "__main__":
    sys.exit(main())
