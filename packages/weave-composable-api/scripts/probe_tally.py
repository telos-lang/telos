"""Tally package-copy `archon check --diagnostic-detail compact --plain` output by root cause.

Reads diagnostics on stdin. Cause labels come from the inherited historical `weave` probe catalog
(see probes/README.md); a tally from this script describes only the diagnostics supplied to it.
Anything unclassified prints in full below the counts.
"""
import re
import sys
from collections import Counter, defaultdict

text = sys.stdin.read()
causes = Counter()
rows = defaultdict(list)

for block in re.split(r"\n(?=error\[|warning\[)", text):
    head = re.match(r"(error|warning)\[([^\]]*)\]: (.*)", block)
    if not head:
        continue
    level, code, title = head.groups()
    loc = re.search(r"\+-\[(.*?)\]", block)
    where = loc.group(1) if loc else ""
    for package_path in ("weave-composable-api/", "weave/"):
        if package_path in where:
            where = where.rsplit(package_path, 1)[1]
            break
    source = re.search(r"\n\s*\d+ \| (.*)", block)
    line = source.group(1).strip() if source else ""
    note = re.search(r"`-- (.*)", block)
    note = note.group(1) if note else ""

    if level == "warning":
        cause = "warning"
    elif code == "compiler.executable.capture_failed" and "proxy" in title:
        cause = "lowering: proxy creation is not portable (UnportableProxyCreation)"
    elif code == "toolchain.selection.failed":
        cause = "stale binaries: rebuild with probe.sh tools"
    elif "#" in line and code.startswith("type."):
        cause = "selector literal types as Symbol, not Selector"
    elif "TransformSend" in note:
        cause = "TransformSend conformance rejected"
    elif code == "match.analysis.blocked":
        cause = "match coverage blocked (usually a knock-on of an earlier error)"
    elif "`Intercept`" in note:
        cause = "Intercept conformance rejected"
    elif "expected parameter type `body`" in note:
        cause = "closure body is not Unit (testkit suite.case)"
    elif "`values`" in note:
        cause = "rest-parameter call rejected"
    else:
        cause = "other: " + code
    causes[cause] += 1
    rows[cause].append((where, line[:90]))

if not causes:
    first = text.strip().splitlines()
    print(first[0] if first else "no output")
    sys.exit(0)

total = sum(causes.values())
print(f"{total} diagnostics")
for cause, count in causes.most_common():
    print(f"  {count:3d}  {cause}")
for cause, items in rows.items():
    if cause.startswith("other:") or len(items) <= 6:
        for where, line in items:
            if where or line:
                print(f"        {where.split('/')[-1]}  {line}")
