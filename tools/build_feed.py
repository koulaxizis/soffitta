#!/usr/bin/env python3
"""Write the site's RSS feeds, whatsnew/el.xml (Greek) and whatsnew/en.xml, from catalog.json.

Only published versions count, as in build_news.py: catalog.json holds the
versions of the published GitHub releases, and changelog entries above them are
left out, so a version waiting for its release round is never announced.

One item per day: the releases of the same day (one tool, or a round of many
tools) become one item, as FEEDS-1 asks. Its guid, soffitta-<date>, never changes
and is never reused. Each item carries a <kx:summary> for koulaxizis.gr: at most
280 characters, counted as code points, with exactly one link (the last word). The Greek feed follows FEEDS-1 of the koulaxizis.gr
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
SUMMARY = 280
SITE = "https://soffitta.site"
RELEASES = "https://github.com/koulaxizis/soffitta/releases"
TEXT = {
    "el": {
        "title": "Soffitta: Τι νέο",
        "home": SITE + "/el/",
        "desc": "Οι νέες εκδόσεις των εργαλείων Soffitta, μικρών δωρεάν εφαρμογών για Windows, Linux και macOS: "
                "νέα εργαλεία, νέες δυνατότητες και διορθώσεις, από τις σημειώσεις έκδοσης.",
        "many": "{n} εργαλεία στην {v}",
        "many_mixed": "νέες εκδόσεις σε {n} εργαλεία",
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
        "many_mixed": "new versions of {n} tools",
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
    """{date: {tool id: (name, version, items)}} for one language, published only."""
    out = {}
    for date, v, tid, l, name, items in entries(catalog):
        if l != lang or not date:
            continue
        day = out.setdefault(date, {})
        # Two versions of one tool on one day: keep the newer, with both lists of changes.
        if tid in day:
            old = day[tid]
            if ver(v) > ver(old[1]):
                day[tid] = (name, v, list(items) + list(old[2]))
            else:
                day[tid] = (old[0], old[1], list(old[2]) + list(items))
        else:
            day[tid] = (name, v, list(items))
    return out


def sentence(text):
    """The first full sentence of a changelog item, plain: unlike plain() it keeps a colon and
    the words after it, and does not stop at an abbreviation such as «π.χ.» or «e.g.»."""
    text = re.sub(r"\*\*(.*?)\*\*", r"\1", text)
    text = re.sub(r"`(.*?)`", r"\1", text)
    text = re.sub(r"\[(.*?)\]\(.*?\)", r"\1", text).strip()
    for m in re.finditer(r"[.;!?](\s|$)", text):
        word = text[:m.start()].rsplit(" ", 1)[-1]
        if m.group(0)[0] == "." and re.fullmatch(r"\(?(\w\.)*\w", word) and len(word.replace(".", "").strip("(")) <= 2:
            continue
        return text[:m.start()].rstrip(",;:·")
    return text.rstrip(".;:·")


def fit(parts, room):
    """Join sentences while they fit in room characters; cut the first one if it alone is too long."""
    out = ""
    for p in parts:
        add = (" " if out else "") + p
        if len(out) + len(add) <= room:
            out += add
        elif not out:
            out = short(p, room - 1)
            break
    return out


def item(date, tools, lang):
    t = TEXT[lang]
    n = len(tools)
    if n == 1:
        tid, (name, v, items) = next(iter(tools.items()))
        head = f"{name} {v}"
        what = plain(items[0]) if items else ""
        full = items[0] if items else ""
        link = f"{t['home']}#{tid}"
        extra = [sentence(x) + "." for x in items[1:]]
    else:
        versions = {x[1] for x in tools.values()}
        all_new = versions == {"1.0.0"}
        firsts = [plain(x[2][0]) for x in tools.values() if x[2]]
        best = max(set(firsts), key=firsts.count) if firsts else ""
        common = best if best and firsts.count(best) * 2 >= len(firsts) else ""
        # The common line in full when the tools share it word for word and it does not speak of
        # "this tool" (which reads wrongly for a group); otherwise its short form.
        fulls = {sentence(x[2][0]) for x in tools.values() if x[2] and plain(x[2][0]) == common}
        full = fulls.pop() if common and len(fulls) == 1 else common
        if re.search(r"εργαλεί|\btool\b", full, re.I):
            full = common
        if all_new:
            head = t["new"].format(n=n)
            what = t["first"]
            full = ", ".join(sorted(x[0] for x in tools.values()))
        else:
            v = next(iter(versions)) if len(versions) == 1 else None
            head = t["many"].format(n=n, v=v) if v else t["many_mixed"].format(n=n)
            what = common or t["round"]
            full = full or t["round"]
        link = t["home"]
        # The tools whose news differs from the common line, new tools first.
        rest = sorted(((k, x) for k, x in tools.items() if x[2] and plain(x[2][0]) != common and not all_new),
                      key=lambda kv: (kv[1][1] != "1.0.0", kv[1][0].lower()))
        extra = [f"{x[0]} {x[1]}: {sentence(x[2][0])}." for k, x in rest]
    title = f"Soffitta · {head}" + (f": {short(what)}" if what else "")
    # kx:summary for koulaxizis.gr: at most 280 characters with exactly one link, the link last.
    lead = f"Soffitta · {head}" + (f": {sentence(full)}." if full else ".")
    summary = fit([lead] + extra, SUMMARY - 1 - len(link)) + " " + link
    if len(summary) > SUMMARY or len(re.findall(r"https?://\S+", summary)) != 1:
        raise SystemExit(f"build_feed: summary of {date} breaks the 280 characters / one link rule")
    body = ["<ul>"]
    for tid, (name, v, items) in sorted(tools.items(), key=lambda kv: kv[1][0].lower()):
        text = " ".join(inline(x) for x in items)
        body.append(f"<li><strong>{html.escape(name)} {v}</strong>" + (f": {text}" if text else "") + "</li>")
    body.append("</ul>")
    body.append(f'<p>{html.escape(t["footer"])}<a href="{t["home"]}">{t["home"]}</a></p>')
    when = datetime.strptime(date, "%Y-%m-%d").replace(hour=12, tzinfo=timezone.utc)
    return {
        "title": title,
        "link": link,
        "guid": f"soffitta-{date}",
        "date": when,
        "summary": summary,
        "html": "".join(body),
    }


def rss(catalog, lang):
    t = TEXT[lang]
    g = groups(catalog, lang)
    items = [item(d, g[d], lang) for d in sorted(g, reverse=True)[:ITEMS]]
    try:
        built = datetime.strptime(catalog.get("generated", ""), "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
    except ValueError:
        built = items[0]["date"] if items else datetime(2026, 12, 19, tzinfo=timezone.utc)
    self_url = f"{SITE}/whatsnew/{lang}.xml"
    e = lambda s: html.escape(s, quote=True)  # noqa: E731
    out = ['<?xml version="1.0" encoding="UTF-8"?>',
           '<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom" xmlns:kx="https://koulaxizis.gr/ns/updates">',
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
                f"      <kx:summary>{e(it['summary'])}</kx:summary>",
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
