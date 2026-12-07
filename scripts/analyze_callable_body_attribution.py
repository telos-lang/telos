#!/usr/bin/env python3
"""Reconcile detailed callable-body timings by span ancestry, not global sums.

Each phase's exclusive time subtracts the union of its immediate children.
The initial interval's partition residual is independent of its unclassified
computational wall time. Sibling overlap is reported rather than hidden.
Debug results validate instrumentation shape; they do not certify speedups.
"""
from __future__ import annotations

import argparse
import json
from collections import Counter, defaultdict
from pathlib import Path

INITIAL = "semantic.update.callable_bodies.initial"
PARTITIONS = {f"{INITIAL}.{name}" for name in ("setup", "first_pass", "convergence", "main")}
REQUEST = "callable_body.request"
SNAPSHOT = "semantic.callable_signature_snapshot"
CATEGORIES = {
    "callable_body.preparation": "query preparation remainder",
    "callable_body.reuse_validation": "reuse validation",
    "callable_body.relocation": "relocation remainder",
    "callable_body.recompute_lifecycle": "recompute setup remainder",
    "callable_body.checker": "checker",
    "callable_body.post_checker": "post-checker / publication",
    "callable_body.fingerprint": "formal fingerprint",
    "callable_body.declaration_contract": "contract acquisition",
    "callable_body.contract_currentness": "contract currentness",
    "callable_body.dependency_replay.query": "query dependency replay",
    "callable_body.dependency_replay.session": "session dependency replay",
    "callable_body.wake_roots": "changed dependency wake traversal",
    SNAPSHOT: "signature snapshots",
    SNAPSHOT + ".drop": "signature snapshot destruction",
    "semantic.body_session.revalidation": "session body revalidation setup / integration",
    "semantic.body_session.witness_revalidation": "session witness revalidation setup / integration",
    "semantic.body_session.validation_publication": "session body validation publication",
    "semantic.body_session.effective_signature_publication": "effective signature publication",
    "semantic.body_session.field_lifecycle": "field lifecycle settlement",
    "semantic.body_session.conformance_settlement": "conformance head / route settlement",
    "semantic.body_session.generic_barrier": "generic conformance barrier",
    "semantic.body_session.witness_plans": "witness plan construction / publication",
    REQUEST: "request remainder",
}


def interval(span):
    start = int(span["start_offset_ns"])
    return start, start + int(span["duration_ns"])


def union_ns(intervals):
    end = None
    total = 0
    for a, b in sorted(intervals):
        if b <= a:
            continue
        if end is None or a >= end:
            total += b - a
            end = b
        elif b > end:
            total += b - end
            end = b
    return total


def clipped(parent, child):
    a, b = interval(parent)
    c, d = interval(child)
    return max(a, c), min(b, d)


def analyze(report):
    spans = report.get("spans", [])
    children = defaultdict(list)
    for span in spans:
        children[span.get("parent_id")].append(span)
    roots = [s for s in spans if s["phase"] == INITIAL]
    if not roots:
        raise ValueError("report contains no initial callable-body spans (possibly exact no-op)")
    rows = []
    for root in roots:
        wall = int(root["duration_ns"])
        parts = [s for s in children[root["id"]] if s["phase"] in PARTITIONS]
        partition_covered = union_ns(clipped(root, s) for s in parts)
        costs = Counter()
        partition_costs = defaultdict(Counter)
        families = defaultdict(Counter)
        keys = defaultdict(set)
        wakes = Counter()
        snapshot_outcomes = Counter()
        snapshot_sites = defaultdict(Counter)
        requests_by_key = defaultdict(list)
        overlap = 0
        detached = 0
        request_total = 0

        def visit(span, category=None, partition="outside partition"):
            nonlocal overlap, detached, request_total
            phase = span["phase"]
            if phase in PARTITIONS:
                partition = phase.removeprefix(INITIAL + ".")
                category = None
            category = CATEGORIES.get(phase, category)
            if phase == REQUEST:
                tags = span.get("tags", {})
                family = tags.get("body_family", "unknown")
                families[family]["requests"] += 1
                families[family][tags.get("lifecycle", "unknown")] += 1
                families[family]["outcome:" + span.get("outcome", "unknown")] += 1
                if "callable_key" in tags:
                    keys[family].add(tags["callable_key"])
                    requests_by_key[tags["callable_key"]].append(span)
                request_total += 1
            if phase == SNAPSHOT or phase == SNAPSHOT + ".drop":
                tags = span.get("tags", {})
                site = tags.get("site", "untagged")
                bucket = snapshot_sites[site]
                if phase == SNAPSHOT:
                    snapshot_outcomes[span.get("outcome", "unknown")] += 1
                    bucket["clones"] += 1
                    bucket["clone_ns"] += int(span["duration_ns"])
                    for field in ("visible_entries", "local_entries", "owned_entries"):
                        if field in tags:
                            bucket[field] += int(tags[field])
                else:
                    bucket["drops"] += 1
                    bucket["drop_ns"] += int(span["duration_ns"])
            if phase == "callable_body.wake_roots":
                for kind, count in span.get("tags", {}).items():
                    wakes[kind] += int(count)
            descendants = children[span["id"]]
            intervals = [clipped(span, child) for child in descendants]
            covered = union_ns(intervals)
            summed = sum(max(0, b - a) for a, b in intervals)
            overlap += summed - covered
            detached += sum(max(0, int(c["duration_ns"]) - max(0, b-a))
                            for c, (a,b) in zip(descendants, intervals))
            exclusive = max(0, int(span["duration_ns"]) - covered)
            label = category or "unclassified session orchestration"
            costs[label] += exclusive
            partition_costs[partition][label] += exclusive
            for child in descendants:
                visit(child, category, partition)

        visit(root)
        repeat_work = Counter()
        repeated_keys = []
        for key, requests in requests_by_key.items():
            seen_recompute = False
            seen_ready = False
            repeated = Counter()
            for request in sorted(requests, key=lambda s: s["start_offset_ns"]):
                if request.get("tags", {}).get("lifecycle") != "recompute":
                    continue
                kind = ("repeat_after_ready" if seen_ready else
                        "repeat_after_nonready" if seen_recompute else
                        "first_recompute")
                # Only the current request owns these direct or nested spans;
                # a nested request is its own semantic execution.
                def work(s):
                    for child in children[s["id"]]:
                        if child["phase"] == REQUEST:
                            continue
                        yield child
                        yield from work(child)
                sub = list(work(request))
                checker_ns = sum(int(s["duration_ns"]) for s in sub
                                 if s["phase"] == "callable_body.checker")
                post_ns = sum(int(s["duration_ns"]) for s in sub
                              if s["phase"] == "callable_body.post_checker")
                repeat_work[kind + "_count"] += 1
                repeat_work[kind + "_checker_ns"] += checker_ns
                repeat_work[kind + "_post_checker_ns"] += post_ns
                if kind.startswith("repeat"):
                    repeated["attempts"] += 1
                    repeated["checker_ns"] += checker_ns
                    repeated["post_checker_ns"] += post_ns
                seen_recompute = True
                seen_ready |= request.get("outcome") == "success"
            if repeated:
                repeated_keys.append({"key": key, **repeated})
        repeated_keys.sort(key=lambda r: -r.get("checker_ns", 0))
        rows.append({
            "wall_ns": wall,
            "partition_residual_ns": max(0, wall - partition_covered),
            "computational_residual_ns": costs["unclassified session orchestration"],
            "exclusive_sum_ns": sum(costs.values()),
            "overlap_ns": overlap,
            "outside_parent_ns": detached,
            "partitions_ns": {s["phase"]: s["duration_ns"] for s in parts},
            "costs_ns": dict(costs),
            "partition_costs_ns": {k: dict(v) for k, v in partition_costs.items()},
            "request_count": request_total,
            "families": {k: {**v, "distinct_keys": len(keys[k])} for k, v in families.items()},
            "snapshot_outcomes": dict(snapshot_outcomes),
            "snapshot_sites": {k: dict(v) for k, v in snapshot_sites.items()},
            "repeat_work": dict(repeat_work),
            "top_repeated_keys": repeated_keys[:20],
            "wake_stale_edges_by_kind": dict(wakes),
        })
    return rows


def validate(report, rows):
    """Reject malformed detailed accounting, not legitimate semantic terminals."""
    issues = []
    spans = report.get("spans", [])
    counters = report.get("counters", {})
    requests = [s for s in spans if s["phase"] == REQUEST]
    if len(requests) != counters.get("callable_body_requests", 0):
        issues.append("request span/counter mismatch")
    terminals = ("direct_reuse", "revalidated_reuse", "relocated_reuse",
                 "recomputed", "blocked", "cancelled", "budget_exceeded", "failed")
    if sum(counters.get("callable_body_" + name, 0) for name in terminals) != len(requests):
        issues.append("request terminal-counter conservation failed")
    if any(s.get("outcome") != "success" for s in spans if s["phase"] == SNAPSHOT):
        issues.append("non-success signature clone outcome")
    for i, row in enumerate(rows, 1):
        if row["overlap_ns"] or row["outside_parent_ns"]:
            issues.append(f"initial phase {i}: overlapping/detached child intervals")
        if row["exclusive_sum_ns"] != row["wall_ns"]:
            issues.append(f"initial phase {i}: exclusive-time conservation failed")
        if row["partition_residual_ns"] > max(100_000, row["wall_ns"] // 100):
            issues.append(f"initial phase {i}: excessive phase-partition residual")
        for site, counts in row["snapshot_sites"].items():
            if site != "untagged" and counts.get("clones", 0) != counts.get("drops", 0):
                issues.append(f"initial phase {i}: snapshot lifetime imbalance at {site}")
    return issues


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reports", nargs="+", type=Path)
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--check", action="store_true", help="Fail on structural accounting defects")
    args = parser.parse_args()
    results = []
    failed = False
    for path in args.reports:
        report = json.loads(path.read_text())
        try:
            rows = analyze(report)
        except ValueError as exc:
            results.append({"report": str(path), "error": str(exc)})
            if not args.json:
                print(f"{path}: {exc}")
            failed |= args.check
            continue
        issues = validate(report, rows)
        failed |= args.check and bool(issues)
        results.append({"report": str(path), "initial_phases": rows, "validation_issues": issues})
        if args.json:
            continue
        print()
        print(path)
        print("  Structural validation:", "; ".join(issues) if issues else "PASS")
        for i, row in enumerate(rows, 1):
            wall = row["wall_ns"]
            print(f"  Initial phase {i}: {wall / 1e6:.3f} ms")
            for field in ("partition_residual_ns", "computational_residual_ns",
                          "exclusive_sum_ns", "overlap_ns", "outside_parent_ns"):
                value = row[field]
                print(f"  {field}: {value / 1e6:.3f} ms ({100 * value / max(1, wall):.2f}%)")
            for label, value in sorted(row["costs_ns"].items(), key=lambda kv: -kv[1]):
                print(f"    {label:46s} {value / 1e6:10.3f} ms")
            print("  Body families:", json.dumps(row["families"], sort_keys=True))
            print("  Repeat work:", row["repeat_work"])
            print("  Snapshot outcomes:", row["snapshot_outcomes"])
            print("  Snapshot sites:", row["snapshot_sites"])
            print("  Wake edges by root kind:", row["wake_stale_edges_by_kind"])
    if args.json:
        print(json.dumps(results[0] if len(results) == 1 else results, indent=2))
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
