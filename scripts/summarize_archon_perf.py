#!/usr/bin/env python3
"""Summarize an Archon/telos-observability JSON performance report."""

from __future__ import annotations

import argparse
import json
from collections import defaultdict
from pathlib import Path
from typing import Any


def ns_ms(value: int) -> float:
    return value / 1_000_000.0


def md_cell(value: Any, limit: int = 140) -> str:
    text = str(value).replace("\n", " ").replace("|", "\\|")
    return text if len(text) <= limit else text[: limit - 1] + "…"


def union_ns(intervals: list[tuple[int, int]]) -> int:
    if not intervals:
        return 0
    intervals.sort()
    total = 0
    start, end = intervals[0]
    for next_start, next_end in intervals[1:]:
        if next_start <= end:
            end = max(end, next_end)
        else:
            total += end - start
            start, end = next_start, next_end
    return total + end - start


def child_covered_ns(span: dict[str, Any], children: list[dict[str, Any]]) -> int:
    parent_start = int(span["start_offset_ns"])
    parent_end = parent_start + int(span["duration_ns"])
    intervals: list[tuple[int, int]] = []
    for child in children:
        start = max(parent_start, int(child["start_offset_ns"]))
        end = min(parent_end, int(child["start_offset_ns"]) + int(child["duration_ns"]))
        if end > start:
            intervals.append((start, end))
    return union_ns(intervals)


def summarize(report: dict[str, Any]) -> str:
    spans = report.get("spans", [])
    by_id = {int(span["id"]): span for span in spans}
    children: dict[int, list[dict[str, Any]]] = defaultdict(list)
    roots: list[dict[str, Any]] = []
    for span in spans:
        parent = span.get("parent_id")
        if parent is None or int(parent) not in by_id:
            roots.append(span)
        else:
            children[int(parent)].append(span)

    phase_stats: dict[str, dict[str, int]] = defaultdict(lambda: {"count": 0, "inclusive": 0, "exclusive": 0, "max": 0})
    for span in spans:
        duration = int(span["duration_ns"])
        covered = child_covered_ns(span, children.get(int(span["id"]), []))
        exclusive = max(0, duration - covered)
        stat = phase_stats[str(span["phase"])]
        stat["count"] += 1
        stat["inclusive"] += duration
        stat["exclusive"] += exclusive
        stat["max"] = max(stat["max"], duration)

    elapsed = int(report.get("elapsed_ns", 0))
    metadata = report.get("metadata", {})
    lines = [
        "# Archon performance report summary",
        "",
        f"- Run: `{metadata.get('run_id', 'unknown')}`",
        f"- Workload: `{metadata.get('workload', 'unknown')}`",
        f"- Observability: `{metadata.get('observability_level', 'unknown')}`",
        f"- Source revision: `{metadata.get('source_revision', 'unknown')}`",
        f"- Recorder elapsed: **{ns_ms(elapsed):,.3f} ms**",
        f"- Spans: **{len(spans)}**",
        f"- Query metric rows: **{len(report.get('query_metrics', []))}**",
        "",
        "## Phase attribution",
        "",
        "Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.",
        "",
        "| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |",
        "|---|---:|---:|---:|---:|",
    ]
    ranked = sorted(phase_stats.items(), key=lambda item: (-item[1]["exclusive"], -item[1]["inclusive"], item[0]))
    for phase, stat in ranked:
        lines.append(
            f"| `{phase}` | {stat['count']} | {ns_ms(stat['inclusive']):,.3f} | "
            f"{ns_ms(stat['exclusive']):,.3f} | {ns_ms(stat['max']):,.3f} |"
        )

    root_intervals = [
        (int(span["start_offset_ns"]), int(span["start_offset_ns"]) + int(span["duration_ns"]))
        for span in roots
    ]
    covered_root = union_ns(root_intervals)
    unattributed = max(0, elapsed - covered_root)
    lines.extend(
        [
            "",
            "## Recorder coverage",
            "",
            f"- Root-span union: **{ns_ms(covered_root):,.3f} ms**",
            f"- Recorder time outside root spans: **{ns_ms(unattributed):,.3f} ms**",
        ]
    )

    query_rows = report.get("query_metrics", [])
    if query_rows:
        additive = (
            "requests",
            "direct_reuse",
            "revalidated_reuse",
            "recomputed",
            "invalidated",
            "blocked",
            "cancelled",
            "budget_exceeded",
            "failed",
            "recompute_duration_ns",
        )
        by_kind: dict[str, dict[str, int]] = {}
        for row in query_rows:
            kind = str(row.get("query_kind", ""))
            agg = by_kind.setdefault(kind, {key: 0 for key in additive} | {"recompute_duration_max_ns": 0})
            for key in additive:
                agg[key] += int(row.get(key, 0))
            agg["recompute_duration_max_ns"] = max(
                agg["recompute_duration_max_ns"],
                int(row.get("recompute_duration_max_ns", 0)),
            )

        lines.extend(
            [
                "",
                "## Semantic query totals",
                "",
                "Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.",
                "",
                "| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |",
                "|---|---:|---:|---:|---:|---:|---:|---:|",
            ]
        )
        for kind, row in sorted(
            by_kind.items(),
            key=lambda item: (
                -item[1]["recompute_duration_ns"],
                -item[1]["recomputed"],
                item[0],
            ),
        ):
            lines.append(
                f"| `{md_cell(kind)}` | {row['requests']} | {row['direct_reuse']} | "
                f"{row['revalidated_reuse']} | {row['recomputed']} | {row['invalidated']} | "
                f"{ns_ms(row['recompute_duration_ns']):,.3f} | "
                f"{ns_ms(row['recompute_duration_max_ns']):,.3f} |"
            )

        attributed_rows = [row for row in query_rows if row.get("attribution")]
        if attributed_rows:
            lines.extend(
                [
                    "",
                    "## Hottest semantic attribution rows",
                    "",
                    "Top 40 detailed rows ranked by measured recomputation time.",
                    "",
                    "| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |",
                    "|---|---|---|---|---:|---:|---:|---:|",
                ]
            )
            attributed_rows.sort(
                key=lambda row: (
                    -int(row.get("recompute_duration_ns", 0)),
                    -int(row.get("recomputed", 0)),
                    str(row.get("query_kind", "")),
                )
            )
            for row in attributed_rows[:40]:
                attribution = row.get("attribution") or {}
                lines.append(
                    f"| `{md_cell(row.get('query_kind', ''))}` | "
                    f"`{md_cell(attribution.get('scope', ''))}` | "
                    f"`{md_cell(attribution.get('module', '') or '')}` | "
                    f"`{md_cell(attribution.get('entity', '') or '')}` | "
                    f"{row.get('requests', 0)} | {row.get('recomputed', 0)} | "
                    f"{ns_ms(int(row.get('recompute_duration_ns', 0))):,.3f} | "
                    f"{ns_ms(int(row.get('recompute_duration_max_ns', 0))):,.3f} |"
                )

    counters = report.get("counters", {})
    if counters:
        lines.extend(["", "## Counters", "", "| Counter | Value |", "|---|---:|"])
        for name, value in sorted(counters.items(), key=lambda item: (-int(item[1]), item[0])):
            lines.append(f"| `{name}` | {int(value):,} |")

    distributions = report.get("distributions", {})
    if distributions:
        timed = [(name, row) for name, row in sorted(distributions.items()) if name.endswith("_ns")]
        scalar = [(name, row) for name, row in sorted(distributions.items()) if not name.endswith("_ns")]
        if timed:
            lines.extend(
                [
                    "",
                    "## Timed distributions",
                    "",
                    "| Distribution | Count | Sum ms | Avg µs | Max ms |",
                    "|---|---:|---:|---:|---:|",
                ]
            )
            for name, row in timed:
                count = int(row.get("count", 0))
                total = int(row.get("sum", 0))
                maximum = int(row.get("max", 0))
                average_us = (total / count / 1_000.0) if count else 0.0
                lines.append(
                    f"| `{name}` | {count:,} | {ns_ms(total):,.3f} | {average_us:,.3f} | {ns_ms(maximum):,.3f} |"
                )
        if scalar:
            lines.extend(["", "## Scalar distributions", "", "| Distribution | Count | Sum | Average | Max |", "|---|---:|---:|---:|---:|"])
            for name, row in scalar:
                count = int(row.get("count", 0))
                total = int(row.get("sum", 0))
                maximum = int(row.get("max", 0))
                average = (total / count) if count else 0.0
                lines.append(f"| `{name}` | {count:,} | {total:,} | {average:,.3f} | {maximum:,} |")

    lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("report", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()

    report = json.loads(args.report.read_text())
    rendered = summarize(report)
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(rendered)
    else:
        print(rendered)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
