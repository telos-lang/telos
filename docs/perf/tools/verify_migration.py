#!/usr/bin/env python3
"""Verify migrated evidence hashes and historical P7 row accounting."""
import csv
import hashlib
import json
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PERF = ROOT / "docs/perf"
manifest = json.loads((PERF / "migration.json").read_text())
errors = []
raw = 0
for row in manifest["files"]:
    p = ROOT / row["to"]
    if not p.is_file():
        errors.append(f"missing: {p}")
        continue
    if p.suffix in (".csv", ".json", ".txt"):
        raw += 1
        actual = hashlib.sha256(p.read_bytes()).hexdigest()
        if actual != row["original_sha256"]:
            errors.append(f"raw evidence changed: {p}")
p7 = PERF / "runs/2026-10-19-perf003-p7"
for name, n, status, pids in (
    ("RAW-COLD.csv", 80, "SUCCESS", 80),
    ("RAW-WARM.csv", 40, "SUCCESS", 2),
    ("RAW-RUNTIME.csv", 20, "RUNTIME_ERROR", 20),
):
    with (p7 / name).open(newline="") as f:
        rows = list(csv.DictReader(f))
    outcomes = Counter(r["exit_status"] for r in rows)
    identities = len({r["process_id"] for r in rows})
    if len(rows) != n or outcomes != {status: n} or identities != pids:
        errors.append(f"unexpected historical row accounting: {name}")
    print(f"{name}: {len(rows)} rows, {dict(outcomes)}, {identities} PIDs")
for old in ("perf-log", "performance", "perf003-p7-audit"):
    if (ROOT / "docs" / old).exists():
        errors.append(f"old directory still exists: {old}")
if errors:
    raise SystemExit("\n".join(errors))
print(f"PASS: {len(manifest['files'])} relocated files, {raw} raw evidence hashes unchanged")
