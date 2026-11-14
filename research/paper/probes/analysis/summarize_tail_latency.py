"""Hierarchical tail-latency summary for P23 dispatch samples.

Input CSV:
scenario,variant,process_id,block_id,operation_index,latency_ns,allocations,target_ok,checksum

Processes are the independent experimental units. Bootstrap resampling first
selects processes, then blocks within each selected process, preserving all
operations in a sampled block. Individual sends are never treated as independent
replicates.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

import argparse
import csv
import json
import math
from pathlib import Path
import random
import statistics
import sys
from typing import Iterable


QUANTILES = (0.50, 0.95, 0.99)


def quantile(values: list[float], probability: float) -> float:
    if not values:
        raise ValueError("quantile requires nonempty values")
    if probability < 0 or probability > 1:
        raise ValueError("invalid quantile probability")
    ordered = sorted(values)
    position = (len(ordered) - 1) * probability
    lower = int(position)
    upper = min(lower + 1, len(ordered) - 1)
    return ordered[lower] + (
        position - lower
    ) * (ordered[upper] - ordered[lower])


def _bool(value: str, field: str) -> bool:
    lowered = value.strip().lower()
    if lowered == "true":
        return True
    if lowered == "false":
        return False
    raise ValueError(f"{field} must be true or false")


def _percentile_interval(values: list[float]) -> list[float]:
    return [
        quantile(values, 0.025),
        quantile(values, 0.975),
    ]


def summarize_tail_latency(
    rows: Iterable[dict[str, str]],
    *,
    resamples: int = 10000,
    seed: int = 20261114,
) -> dict[str, object]:
    if resamples < 100:
        raise ValueError("use at least 100 bootstrap resamples")

    groups: dict[
        tuple[str, str],
        dict[str, dict[str, list[tuple[float, int, bool, str]]]],
    ] = {}
    seen_operations: set[tuple[str, str, str, str, int]] = set()

    for row in rows:
        scenario = row["scenario"].strip()
        variant = row["variant"].strip()
        process_id = row["process_id"].strip()
        block_id = row["block_id"].strip()
        checksum = row["checksum"].strip()
        if not all((scenario, variant, process_id, block_id, checksum)):
            raise ValueError("identity/checksum fields must be nonempty")

        operation_index = int(row["operation_index"])
        latency = float(row["latency_ns"])
        allocations = int(row["allocations"])
        target_ok = _bool(row["target_ok"], "target_ok")

        if operation_index < 0:
            raise ValueError("operation_index must be nonnegative")
        if not math.isfinite(latency) or latency <= 0:
            raise ValueError("latency_ns must be finite and positive")
        if allocations < 0:
            raise ValueError("allocations must be nonnegative")

        identity = (
            scenario,
            variant,
            process_id,
            block_id,
            operation_index,
        )
        if identity in seen_operations:
            raise ValueError("duplicate operation identity")
        seen_operations.add(identity)

        process = groups.setdefault(
            (scenario, variant),
            {},
        ).setdefault(process_id, {})
        process.setdefault(block_id, []).append(
            (latency, allocations, target_ok, checksum)
        )

    if not groups:
        raise ValueError("no dispatch observations")

    rng = random.Random(seed)
    output: dict[str, object] = {}

    for (scenario, variant), processes in sorted(groups.items()):
        if len(processes) < 2:
            raise ValueError(
                f"{scenario}/{variant} needs at least two independent processes"
            )
        if any(len(blocks) < 2 for blocks in processes.values()):
            raise ValueError(
                f"{scenario}/{variant} needs at least two blocks per process"
            )

        all_observations = [
            observation
            for blocks in processes.values()
            for observations in blocks.values()
            for observation in observations
        ]
        latencies = [observation[0] for observation in all_observations]
        allocations = [observation[1] for observation in all_observations]
        target_failures = sum(
            1 for observation in all_observations if not observation[2]
        )

        bootstrap: dict[float, list[float]] = {
            probability: [] for probability in QUANTILES
        }
        process_ids = sorted(processes)

        for _ in range(resamples):
            sampled_latencies: list[float] = []
            sampled_process_ids = rng.choices(
                process_ids,
                k=len(process_ids),
            )
            for process_id in sampled_process_ids:
                blocks = processes[process_id]
                block_ids = sorted(blocks)
                sampled_block_ids = rng.choices(
                    block_ids,
                    k=len(block_ids),
                )
                for block_id in sampled_block_ids:
                    sampled_latencies.extend(
                        observation[0]
                        for observation in blocks[block_id]
                    )
            for probability in QUANTILES:
                bootstrap[probability].append(
                    quantile(sampled_latencies, probability)
                )

        per_process = {}
        for process_id, blocks in sorted(processes.items()):
            process_values = [
                observation[0]
                for observations in blocks.values()
                for observation in observations
            ]
            per_process[process_id] = {
                "blocks": len(blocks),
                "operations": len(process_values),
                "p50_ns": quantile(process_values, 0.50),
                "p95_ns": quantile(process_values, 0.95),
                "p99_ns": quantile(process_values, 0.99),
            }

        output[f"{scenario}/{variant}"] = {
            "scenario": scenario,
            "variant": variant,
            "independent_processes": len(processes),
            "blocks": sum(len(blocks) for blocks in processes.values()),
            "operations": len(all_observations),
            "target_failures": target_failures,
            "allocations_per_send_mean": statistics.mean(allocations),
            "allocations_per_send_median": statistics.median(allocations),
            "latency": {
                "p50_ns": quantile(latencies, 0.50),
                "p95_ns": quantile(latencies, 0.95),
                "p99_ns": quantile(latencies, 0.99),
                "hierarchical_bootstrap_95_ci": {
                    "p50_ns": _percentile_interval(bootstrap[0.50]),
                    "p95_ns": _percentile_interval(bootstrap[0.95]),
                    "p99_ns": _percentile_interval(bootstrap[0.99]),
                },
            },
            "per_process": per_process,
            "scope": (
                "hierarchical process/block bootstrap; operations within a "
                "block are not treated as independent replicates"
            ),
        }

    return {
        "seed": seed,
        "resamples": resamples,
        "groups": output,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    parser.add_argument("--resamples", type=int, default=10000)
    parser.add_argument("--seed", type=int, default=20261114)
    args = parser.parse_args(argv)

    try:
        with args.samples.open(newline="") as handle:
            result = summarize_tail_latency(
                csv.DictReader(handle),
                resamples=args.resamples,
                seed=args.seed,
            )
    except (OSError, ValueError, KeyError) as error:
        print(
            json.dumps(
                {
                    "status": "invalid-dispatch-samples",
                    "reason": str(error),
                },
                sort_keys=True,
            )
        )
        return 1

    print(json.dumps(result, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
