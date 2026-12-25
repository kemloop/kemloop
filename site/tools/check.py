#!/usr/bin/env python3
"""Checks the website's texts: same keys in every language, and the English
text written in index.html (shown without JavaScript) equal to en.json."""

import json
import sys
from html.parser import HTMLParser
from pathlib import Path

SITE = Path(__file__).resolve().parent.parent


class Texts(HTMLParser):
    def __init__(self):
        super().__init__()
        self.key = None
        self.found = {}

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        self.key = attrs.get("data-i18n")
        if "data-i18n-alt" in attrs:
            self.found[attrs["data-i18n-alt"]] = attrs.get("alt", "")

    def handle_data(self, data):
        if self.key:
            self.found[self.key] = self.found.get(self.key, "") + data

    def handle_endtag(self, tag):
        self.key = None


en = json.loads((SITE / "locales/en.json").read_text("utf-8"))
es = json.loads((SITE / "locales/es.json").read_text("utf-8"))
parser = Texts()
parser.feed((SITE / "index.html").read_text("utf-8"))

errors = [f"only in one language: {key}" for key in sorted(en.keys() ^ es.keys())]
errors += [
    f"index.html differs from en.json: {key}"
    for key, text in parser.found.items()
    if en.get(key) != text
]
print("\n".join(errors) or f"ok: {len(en)} texts, {len(parser.found)} in index.html")
sys.exit(bool(errors))
