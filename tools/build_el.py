#!/usr/bin/env python3
"""Write el/index.html, the Greek homepage, from index.html.

The homepage holds both languages; this copy starts in Greek and has its own
address, title, description and social tags, so search engines see the Greek
text at https://soffitta.site/el/. Run it after every change to index.html
(the catalog workflow does). Standard library only.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TITLE = "Soffitta · μικρά δωρεάν εργαλεία για Windows, Linux και macOS"
DESC = ("Μικρά δωρεάν εργαλεία για τον υπολογιστή: κλείσιμο σε χρόνο, καθαρισμός, backup, ιστορικό "
        "προχείρου, στιγμιότυπα, PDF, QR και άλλα. Φορητά, χωρίς εγκατάσταση, λογαριασμό ή παρακολούθηση. "
        "Windows, Linux, macOS.")
OG_TITLE = "Soffitta · μικρά δωρεάν εργαλεία"
OG_DESC = "Εργαλεία για τον υπολογιστή που κάνουν ένα πράγμα καλά. Φορητά, χωρίς εγκατάσταση, λογαριασμό ή παρακολούθηση. Windows, Linux, macOS."
OG_ALT = "Soffitta: μικρά δωρεάν εργαλεία για Windows, Linux και macOS"


def attr(text, pattern, value):
    new, n = re.subn(pattern, lambda m: m.group(1) + value.replace("\\", "") + m.group(2), text, count=1)
    if n != 1:
        raise SystemExit(f"build_el: not found: {pattern}")
    return new


def main():
    with open(os.path.join(ROOT, "index.html"), encoding="utf-8") as f:
        s = f.read()
    s = s.replace('<html lang="en">', '<html lang="el">', 1)
    s = attr(s, r"(<title>).*?(</title>)", TITLE)
    s = attr(s, r'(<meta name="description" content=")[^"]*(")', DESC)
    s = attr(s, r'(<link rel="canonical" href=")[^"]*(")', "https://soffitta.site/el/")
    s = attr(s, r'(<meta property="og:title" content=")[^"]*(")', OG_TITLE)
    s = attr(s, r'(<meta property="og:description" content=")[^"]*(")', OG_DESC)
    s = attr(s, r'(<meta property="og:url" content=")[^"]*(")', "https://soffitta.site/el/")
    s = attr(s, r'(<meta property="og:image:alt" content=")[^"]*(")', OG_ALT)
    s = attr(s, r'(<meta property="og:locale" content=")[^"]*(")', "el_GR")
    s = attr(s, r'(<meta property="og:locale:alternate" content=")[^"]*(")', "en_US")
    s = attr(s, r'(<meta name="twitter:title" content=")[^"]*(")', OG_TITLE)
    s = attr(s, r'(<meta name="twitter:description" content=")[^"]*(")', OG_DESC)
    s = s.replace("<!-- news:start", "<!-- el/index.html is written by tools/build_el.py from index.html: change index.html, not this file. -->\n<!-- news:start", 1)
    os.makedirs(os.path.join(ROOT, "el"), exist_ok=True)
    path = os.path.join(ROOT, "el", "index.html")
    old = open(path, encoding="utf-8").read() if os.path.exists(path) else ""
    if old != s:
        with open(path, "w", encoding="utf-8") as f:
            f.write(s)
        print("el/index.html updated")
    else:
        print("el/index.html unchanged")
    return 0


if __name__ == "__main__":
    sys.exit(main())
