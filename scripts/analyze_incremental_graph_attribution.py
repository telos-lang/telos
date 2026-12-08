#!/usr/bin/env python3
"""Check incremental graph attribution in detailed Archon perf reports.

Old reports measure lazy conversion and ordering together; new reports split
them. Compare package.incremental_graph across the schema/phase transition.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path

PACKAGE = "package.incremental_graph"
CAPTURE = "incremental_graph.node_capture"
ORDER = "incremental_graph.canonicalization"
PREFIX = "incremental_graph."


def analyze(path: Path, strict: bool) -> bool:
    report = json.loads(path.read_text())
    spans = report["spans"]
    distributions = report.get("distributions", {})
    groups = [s for s in spans if s["phase"] == PACKAGE]
    errors = []
    def duration(phase):
        return sum(s["duration_ns"] for s in spans if s["phase"] == phase) / 1e6
    def count(name):
        return distributions.get(PREFIX + name, {}).get("count", 0)
    def total(name):
        return distributions.get(PREFIX + name, {}).get("sum", 0)
    print(f"\n{path}")
    print(f"  command={duration('archon.command'):.3f} ms; graph={duration(PACKAGE):.3f} ms ({len(groups)} captures)")
    print(f"  node_capture={duration(CAPTURE):.3f} ms; canonicalization={duration(ORDER):.3f} ms")
    for name, dist in sorted(distributions.items()):
        if name.startswith(PREFIX):
            print(f"  {name}: {dist}")
    if strict:
        for parent in groups:
            children = [s for s in spans if s.get("parent_id") == parent["id"] and s["phase"] in (CAPTURE, ORDER)]
            children.sort(key=lambda s: s["start_offset_ns"])
            if [s["phase"] for s in children] != [CAPTURE, ORDER]:
                errors.append(f"graph span {parent['id']}: missing split capture/order children")
                continue
            start = parent["start_offset_ns"]
            end = start + parent["duration_ns"]
            previous_end = start
            for s in children:
                child_start = s["start_offset_ns"]
                child_end = child_start + s["duration_ns"]
                if not previous_end <= child_start <= child_end <= end:
                    errors.append(f"graph span {parent['id']}: child timing invalid: {s['phase']}")
                previous_end = child_end
        misses = count("source_revision_fingerprint_ns")
        hits = count("source_revision_reused")
        verifies = count("source_revision_verify_ns")
        changed = count("source_revision_changed")
        if not changed and misses != verifies:
            errors.append(f"source revision misses {misses} != verification scans {verifies}")
        if count("source_revision_files") != misses + verifies or count("source_revision_bytes") != misses + verifies:
            errors.append("source scan file/byte samples do not match actual scans")
        if hits != total("source_revision_reused"):
            errors.append("source revision hit sample must be one per reused request")
        if hits and not misses:
            errors.append("source revision hit without any initial scan")
        print(f"  fallback requests={misses + hits}; initial scans={misses}; verification scans={verifies}; hits={hits}; changed={changed}")
    for error in errors:
        print(f"  ERROR: {error}")
    return not errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Require new split graph spans and consistent revision counters")
    parser.add_argument("reports", nargs="+", type=Path)
    args = parser.parse_args()
    results = [analyze(path, args.check) for path in args.reports]
    return 0 if all(results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
