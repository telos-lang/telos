"""Retention-aware memory summary for P23.

Input CSV:
scenario,variant,process_id,sample_index,collection_boundary,
retained_worlds,retained_frames,retained_exact_handles,
retained_family_snapshots,retained_proxies,retained_native_callbacks,
shared_immutable_bytes,candidate_private_bytes,current_world_bytes,
retired_reachable_bytes,unreachable_uncollected_bytes

The analyzer keeps semantic retention classes separate. It does not label
retired-but-reachable bytes as a leak and does not infer reclamation correctness
from RSS alone.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

import argparse
from collections import defaultdict
import csv
import json
from pathlib import Path
import statistics
import sys
from typing import Iterable


COUNT_FIELDS = (
    "retained_worlds",
    "retained_frames",
    "retained_exact_handles",
    "retained_family_snapshots",
    "retained_proxies",
    "retained_native_callbacks",
)

BYTE_FIELDS = (
    "shared_immutable_bytes",
    "candidate_private_bytes",
    "current_world_bytes",
    "retired_reachable_bytes",
    "unreachable_uncollected_bytes",
)


def summarize_memory(
    rows: Iterable[dict[str, str]],
) -> dict[str, object]:
    groups: dict[
        tuple[str, str],
        dict[str, list[dict[str, object]]],
    ] = defaultdict(lambda: defaultdict(list))
    seen: set[tuple[str, str, str, int]] = set()

    for row in rows:
        scenario = row["scenario"].strip()
        variant = row["variant"].strip()
        process_id = row["process_id"].strip()
        boundary = row["collection_boundary"].strip()
        if not all((scenario, variant, process_id, boundary)):
            raise ValueError("identity/collection fields must be nonempty")

        sample_index = int(row["sample_index"])
        if sample_index < 0:
            raise ValueError("sample_index must be nonnegative")

        identity = (
            scenario,
            variant,
            process_id,
            sample_index,
        )
        if identity in seen:
            raise ValueError("duplicate memory sample identity")
        seen.add(identity)

        parsed: dict[str, object] = {
            "sample_index": sample_index,
            "collection_boundary": boundary,
        }
        for field in COUNT_FIELDS + BYTE_FIELDS:
            value = int(row[field])
            if value < 0:
                raise ValueError(f"{field} must be nonnegative")
            parsed[field] = value

        groups[(scenario, variant)][process_id].append(parsed)

    if not groups:
        raise ValueError("no memory observations")

    output = {}
    for (scenario, variant), processes in sorted(groups.items()):
        if len(processes) < 2:
            raise ValueError(
                f"{scenario}/{variant} requires at least two processes"
            )

        process_summaries = {}
        for process_id, samples in sorted(processes.items()):
            ordered = sorted(
                samples,
                key=lambda sample: int(sample["sample_index"]),
            )
            final = ordered[-1]
            process_summaries[process_id] = {
                "samples": len(ordered),
                "final_collection_boundary": final["collection_boundary"],
                "final_counts": {
                    field: final[field] for field in COUNT_FIELDS
                },
                "final_bytes": {
                    field: final[field] for field in BYTE_FIELDS
                },
                "peak_bytes": {
                    field: max(
                        int(sample[field]) for sample in ordered
                    )
                    for field in BYTE_FIELDS
                },
            }

        category_summary = {}
        for field in BYTE_FIELDS:
            finals = [
                int(summary["final_bytes"][field])
                for summary in process_summaries.values()
            ]
            peaks = [
                int(summary["peak_bytes"][field])
                for summary in process_summaries.values()
            ]
            category_summary[field] = {
                "final_per_process_median": statistics.median(finals),
                "final_per_process_max": max(finals),
                "peak_per_process_median": statistics.median(peaks),
                "peak_per_process_max": max(peaks),
            }

        final_root_counts = {}
        for field in COUNT_FIELDS:
            values = [
                int(summary["final_counts"][field])
                for summary in process_summaries.values()
            ]
            final_root_counts[field] = {
                "median": statistics.median(values),
                "max": max(values),
            }

        output[f"{scenario}/{variant}"] = {
            "scenario": scenario,
            "variant": variant,
            "independent_processes": len(processes),
            "processes": process_summaries,
            "byte_categories": category_summary,
            "final_retention_roots": final_root_counts,
            "scope": (
                "semantic retention census; retired_reachable_bytes are "
                "intentional while roots remain and are not classified as leak"
            ),
        }

    return {"groups": output}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    args = parser.parse_args(argv)

    try:
        with args.samples.open(newline="") as handle:
            result = summarize_memory(csv.DictReader(handle))
    except (OSError, ValueError, KeyError) as error:
        print(
            json.dumps(
                {
                    "status": "invalid-memory-samples",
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
