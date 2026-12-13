"""Compare the supplied nine-package capture with the existing CLI matrix."""

import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path

here = Path(__file__).resolve().parent
reports = Path(sys.argv[1])
new = reports / "scratch/run-9pkg"
old = here.parent / "release-2026-12-12/retained-13/matrix"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def diagnostic(folder, name):
    text = (folder / (name + ".txt")).read_text()
    text = re.split(r"(?m)^\s*\d+\.\d+ real\s+", text, maxsplit=1)[0]
    return re.sub(r"/[^\s\[]*/telos-opt-[^/]+/source/", "source/", text.strip())


for f in [
    reports / "telos_compiler_performance_report.md",
    reports / "telos_compiler_speedup_blockers.md",
    new / "samples.json",
]:
    print(f.name, sha(f))
a, b = [json.loads((p / "samples.json").read_text()) for p in [old, new]]
assert b["completed"] and b["exercise"] and not b["compiler_only"] and not b["detailed"]
for k in ["universe", "definition", "binary"]:
    assert a[k] == b[k]
    print(k, b[k])
assert sha(Path(sys.argv[2])) == b["binary"]
assert sha(Path("artifacts/universe.telosc")) == b["universe"]
assert sha(Path("toolchain.toml")) == b["definition"]
print("rows", len(b["samples"]), Counter(s["exit"] for s in b["samples"]))
baseline = {s["name"]: s for s in a["samples"]}
for package in b["inputs"]:
    if package in a["inputs"]:
        assert a["inputs"][package] == b["inputs"][package]
    rows = [
        r
        for r in b["samples"]
        if r["name"].rsplit("-", 1)[0] == package
        or r["name"] == package + "-after-build"
    ]
    for row in rows:
        name = row["name"]
        assert (
            (row["exit"] == 65)
            if (name.endswith("-invalid") or package not in b["edits"])
            else row["exit"] == 0
        )
        if name in baseline:
            for key in ["exit", "action", "artifacts", "outputs"]:
                assert baseline[name][key] == row[key], (name, key)
            if row["exit"]:
                assert diagnostic(old, name) == diagnostic(new, name), name
    print(
        package,
        len(rows),
        rows[0]["wall_ms"],
        rows[1]["wall_ms"],
        "matches earlier" if package in a["inputs"] else "new",
        re.findall(r"error\[([^\]]+)\]", diagnostic(new, rows[0]["name"]))[:1],
    )
