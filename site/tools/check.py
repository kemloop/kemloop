#!/usr/bin/env python3
"""Checks the website's texts: same keys in every language, and the English
text written in the pages (shown without JavaScript) equal to en.json."""

import json
import sys
from html.parser import HTMLParser
from pathlib import Path

SITE = Path(__file__).resolve().parent.parent


class Texts(HTMLParser):
    def __init__(self):
        super().__init__()
        self.key = None
        self.found = []

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        self.key = attrs.get("data-i18n")
        if self.key:
            self.found.append([self.key, ""])
        if "data-i18n-alt" in attrs:
            self.found.append([attrs["data-i18n-alt"], attrs.get("alt", "")])

    def handle_data(self, data):
        if self.key:
            self.found[-1][1] += data

    def handle_endtag(self, tag):
        self.key = None


en = json.loads((SITE / "locales/en.json").read_text("utf-8"))
es = json.loads((SITE / "locales/es.json").read_text("utf-8"))
pages = {}
for page in sorted(SITE.glob("*.html")):
    parser = Texts()
    parser.feed(page.read_text("utf-8"))
    pages[page.name] = parser.found

errors = [f"only in one language: {key}" for key in sorted(en.keys() ^ es.keys())]
errors += [
    f"{page} differs from en.json: {key}"
    for page, texts in pages.items()
    for key, text in texts
    if en.get(key) != text
]
print("\n".join(errors) or f"ok: {len(en)} texts, {len(pages)} pages")
sys.exit(bool(errors))
