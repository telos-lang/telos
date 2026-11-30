#!/usr/bin/env python3
from pathlib import Path
import re
import sys

root = Path(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).resolve().parents[1]).resolve()
missing = []
pattern = re.compile(r"\[[^\]]+\]\(([^)]+)\)")

for markdown in root.rglob("*.md"):
    text = markdown.read_text()
    for match in pattern.finditer(text):
        target = match.group(1).split("#", 1)[0]
        if not target or "://" in target or target.startswith("mailto:"):
            continue
        resolved = (markdown.parent / target).resolve()
        if not resolved.exists():
            missing.append((markdown.relative_to(root), target))

if missing:
    for source, target in missing:
        print(f"broken-link: {source} -> {target}")
    raise SystemExit(1)

print(f"markdown-links: ok ({sum(1 for _ in root.rglob('*.md'))} files)")
