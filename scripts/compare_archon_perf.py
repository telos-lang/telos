#!/usr/bin/env python3
"""Compare Archon performance reports under <root>/<package>/perf/*.json."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any


SEMANTIC_TOP_LEVEL_PHASES = (
    "semantic.update.inputs",
    "semantic.update.structural_shards",
    "semantic.update.invalidation",
    "semantic.update.dependency_graphs",
    "semantic.update.declarations",
    "semantic.update.generic_headers",
    "semantic.update.declaration_surfaces",
    "semantic.update.callable_signatures",
    "semantic.update.conformances",
    "semantic.update.callable_bodies.initial",
    "semantic.update.module_bodies",
    "semantic.update.source_index",
    "semantic.update.advisory",
    "semantic.update.formal_projection",
    "semantic.update.static_definitions",
    "semantic.update.snapshot_publication",
    "semantic.update.effects",
)

SEMANTIC_MODULE_BODY_CHILD_PHASES = (
    "semantic.update.module_bindings",
    "semantic.update.module_initializers",
    "semantic.update.callable_bodies.downstream",
    "semantic.update.diagnostics",
    "semantic.update.module_publication_prep",
)


def ms(ns: int | float) -> float:
    return float(ns) / 1_000_000.0


def load_reports(root: Path) -> list[tuple[str, str, dict[str, Any]]]:
    reports = []
    for path in sorted(root.glob("*/perf/*.json")):
        reports.append((path.parent.parent.name, path.stem, json.loads(path.read_text())))
    if not reports:
        raise SystemExit(f"no performance reports under {root}")
    return reports


def phase_values(report: dict[str, Any], phase: str) -> list[int]:
    return [int(span["duration_ns"]) for span in report.get("spans", []) if span.get("phase") == phase]


def phase_sum_ms(report: dict[str, Any], phase: str) -> float:
    return ms(sum(phase_values(report, phase)))


def phase_count(report: dict[str, Any], phase: str) -> int:
    return len(phase_values(report, phase))


def distribution(report: dict[str, Any], name: str) -> dict[str, int]:
    row = report.get("distributions", {}).get(name, {})
    return {key: int(row.get(key, 0)) for key in ("count", "sum", "max")}


def query_totals(report: dict[str, Any]) -> dict[str, dict[str, int]]:
    fields = ("requests", "direct_reuse", "revalidated_reuse", "recomputed", "invalidated", "recompute_duration_ns")
    totals: dict[str, dict[str, int]] = {}
    for row in report.get("query_metrics", []):
        kind = str(row.get("query_kind", ""))
        agg = totals.setdefault(kind, {field: 0 for field in fields})
        for field in fields:
            agg[field] += int(row.get(field, 0))
    return totals


def render(root: Path, reports: list[tuple[str, str, dict[str, Any]]]) -> str:
    lines = [
        "# Archon performance attribution overview",
        "",
        f"Source directory: {root}",
        "",
        "Phase columns are inclusive durations. Query recompute time is diagnostic attribution and can overlap through nested queries.",
        "",
        "## Run overview",
        "",
        "| Package | State | Recorder ms | Toolchain ms | Universe section ms | Captures | Semantic update ms | Incremental graph ms | Query recompute ms |",
        "|---|---|---:|---:|---:|---:|---:|---:|---:|",
    ]
    keyed: dict[tuple[str, str], dict[str, Any]] = {}
    for package, state, report in reports:
        keyed[(package, state)] = report
        query_ms = ms(sum(row["recompute_duration_ns"] for row in query_totals(report).values()))
        lines.append(
            f"| {package} | {state} | {ms(report.get('elapsed_ns', 0)):,.2f} | "
            f"{phase_sum_ms(report, 'archon.toolchain_load.total'):,.2f} | "
            f"{phase_sum_ms(report, 'universe_artifact.section_validation'):,.2f} | "
            f"{phase_count(report, 'package.capture.total')} | "
            f"{phase_sum_ms(report, 'semantic.update.total'):,.2f} | "
            f"{phase_sum_ms(report, 'package.incremental_graph'):,.2f} | {query_ms:,.2f} |"
        )

    lines += [
        "",
        "## Cold / warm comparison",
        "",
        "| Package | Cold ms | Warm ms | Warm / cold | Cold captures | Warm captures | Cold semantic ms | Warm semantic ms | Cold graph ms | Warm graph ms |",
        "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for package in sorted({package for package, _, _ in reports}):
        cold = keyed.get((package, "state-cold-01"))
        warm = keyed.get((package, "state-warm-01"))
        if not cold or not warm:
            continue
        cold_ms = ms(cold["elapsed_ns"])
        warm_ms = ms(warm["elapsed_ns"])
        lines.append(
            f"| {package} | {cold_ms:,.2f} | {warm_ms:,.2f} | {warm_ms / cold_ms:.3f}x | "
            f"{phase_count(cold, 'package.capture.total')} | {phase_count(warm, 'package.capture.total')} | "
            f"{phase_sum_ms(cold, 'semantic.update.total'):,.2f} | {phase_sum_ms(warm, 'semantic.update.total'):,.2f} | "
            f"{phase_sum_ms(cold, 'package.incremental_graph'):,.2f} | {phase_sum_ms(warm, 'package.incremental_graph'):,.2f} |"
        )

    semantic_reports = [
        (package, state, report)
        for package, state, report in reports
        if any(phase_count(report, phase) for phase in SEMANTIC_TOP_LEVEL_PHASES)
    ]
    if semantic_reports:
        lines += [
            "",
            "## Semantic update stage attribution",
            "",
            "These rows partition the coarse semantic update stages. Nested module-body child phases are excluded here and reported separately below.",
            "",
            "| Package | State | Semantic total ms | Module bodies ms | Initial bodies ms | Signatures ms | Conformances ms | Static ms | Source index ms | Other stages ms | Unattributed ms | Coverage |",
            "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
        ]
        highlighted = {
            "semantic.update.module_bodies",
            "semantic.update.callable_bodies.initial",
            "semantic.update.callable_signatures",
            "semantic.update.conformances",
            "semantic.update.static_definitions",
            "semantic.update.source_index",
        }
        for package, state, report in semantic_reports:
            total_ns = sum(phase_values(report, "semantic.update.total"))
            staged_ns = sum(sum(phase_values(report, phase)) for phase in SEMANTIC_TOP_LEVEL_PHASES)
            other_ns = sum(
                sum(phase_values(report, phase))
                for phase in SEMANTIC_TOP_LEVEL_PHASES
                if phase not in highlighted
            )
            residual_ns = total_ns - staged_ns
            coverage = (staged_ns / total_ns * 100.0) if total_ns else 0.0
            lines.append(
                f"| {package} | {state} | {ms(total_ns):,.2f} | "
                f"{phase_sum_ms(report, 'semantic.update.module_bodies'):,.2f} | "
                f"{phase_sum_ms(report, 'semantic.update.callable_bodies.initial'):,.2f} | "
                f"{phase_sum_ms(report, 'semantic.update.callable_signatures'):,.2f} | "
                f"{phase_sum_ms(report, 'semantic.update.conformances'):,.2f} | "
                f"{phase_sum_ms(report, 'semantic.update.static_definitions'):,.2f} | "
                f"{phase_sum_ms(report, 'semantic.update.source_index'):,.2f} | "
                f"{ms(other_ns):,.2f} | {ms(residual_ns):,.2f} | {coverage:.2f}% |"
            )

    module_detail_reports = [
        (package, state, report)
        for package, state, report in reports
        if any(phase_count(report, phase) for phase in SEMANTIC_MODULE_BODY_CHILD_PHASES)
    ]
    if module_detail_reports:
        lines += [
            "",
            "## Module-body drill-down",
            "",
            "These child spans are nested inside semantic.update.module_bodies; do not add them to the parent duration.",
            "",
            "| Package | State | Module bodies ms | Bindings ms | Initializers ms | Downstream bodies ms | Diagnostics ms | Publication prep ms | Residual ms | Coverage |",
            "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|",
        ]
        for package, state, report in module_detail_reports:
            parent_ns = sum(phase_values(report, "semantic.update.module_bodies"))
            child_ns = sum(sum(phase_values(report, phase)) for phase in SEMANTIC_MODULE_BODY_CHILD_PHASES)
            residual_ns = parent_ns - child_ns
            coverage = (child_ns / parent_ns * 100.0) if parent_ns else 0.0
            lines.append(
                f"| {package} | {state} | {ms(parent_ns):,.2f} | "
                f"{phase_sum_ms(report, 'semantic.update.module_bindings'):,.2f} | "
                f"{phase_sum_ms(report, 'semantic.update.module_initializers'):,.2f} | "
                f"{phase_sum_ms(report, 'semantic.update.callable_bodies.downstream'):,.2f} | "
                f"{phase_sum_ms(report, 'semantic.update.diagnostics'):,.2f} | "
                f"{phase_sum_ms(report, 'semantic.update.module_publication_prep'):,.2f} | "
                f"{ms(residual_ns):,.2f} | {coverage:.2f}% |"
            )

    lines += [
        "",
        "## Incremental graph attribution",
        "",
        "Node samples are persisted query nodes. Dependencies is the total persisted dependency-edge count. Node-capture timing encloses stable-key plus dependency conversion; stable-key sample count can exceed persisted-node count when a candidate is rejected after its primary key is converted.",
        "",
        "| Package | State | Graph ms | Node samples | Stable-key ms | Dependency-key ms | Node-capture ms | Dependencies | Max deps/node |",
        "|---|---|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for package, state, report in reports:
        keys = distribution(report, "incremental_graph.stable_query_key_ns")
        deps = distribution(report, "incremental_graph.dependency_conversion_ns")
        nodes = distribution(report, "incremental_graph.node_capture_ns")
        dep_counts = distribution(report, "incremental_graph.dependencies_per_node")
        if not nodes["count"]:
            continue
        lines.append(
            f"| {package} | {state} | {phase_sum_ms(report, 'package.incremental_graph'):,.2f} | "
            f"{nodes['count']:,} | {ms(keys['sum']):,.2f} | {ms(deps['sum']):,.2f} | "
            f"{ms(nodes['sum']):,.2f} | {dep_counts['sum']:,} | {dep_counts['max']:,} |"
        )

    lines += ["", "## Top semantic query families", ""]
    for package, state, report in reports:
        lines += [
            f"### {package} — {state}",
            "",
            "| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |",
            "|---|---:|---:|---:|---:|",
        ]
        totals = query_totals(report)
        for kind, row in sorted(totals.items(), key=lambda item: (-item[1]["recompute_duration_ns"], item[0]))[:8]:
            lines.append(
                f"| {kind} | {row['requests']:,} | {row['recomputed']:,} | "
                f"{row['direct_reuse']:,} | {ms(row['recompute_duration_ns']):,.2f} |"
            )
        lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("root", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    root = args.root.resolve()
    rendered = render(root, load_reports(root))
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(rendered)
    else:
        print(rendered)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
