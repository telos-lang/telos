"""Publication-pause and post-publication recovery summary for P23.

Input CSV:
scenario,variant,process_id,publication_id,commit_pause_ns,
send_index_after_publish,send_latency_ns,cache_hit,target_ok

This analyzer keeps commit pause and recovery behavior separate. It does not
treat repeated sends within one process as independent experiments.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

import argparse
from collections import defaultdict
import csv
import json
import math
from pathlib import Path
import statistics
import sys
from typing import Iterable


def _bool(value: str, field: str) -> bool:
    lowered = value.strip().lower()
    if lowered == "true":
        return True
    if lowered == "false":
        return False
    raise ValueError(f"{field} must be true or false")


def _quantile(values: list[float], probability: float) -> float:
    if not values:
        raise ValueError("quantile requires nonempty values")
    values = sorted(values)
    position = (len(values) - 1) * probability
    lower = int(position)
    upper = min(lower + 1, len(values) - 1)
    return values[lower] + (
        position - lower
    ) * (values[upper] - values[lower])


def summarize_publication_recovery(
    rows: Iterable[dict[str, str]],
) -> dict[str, object]:
    groups: dict[
        tuple[str, str],
        list[dict[str, object]],
    ] = defaultdict(list)
    seen: set[tuple[str, str, str, str, int]] = set()

    for row in rows:
        scenario = row["scenario"].strip()
        variant = row["variant"].strip()
        process_id = row["process_id"].strip()
        publication_id = row["publication_id"].strip()
        if not all((scenario, variant, process_id, publication_id)):
            raise ValueError("identity fields must be nonempty")

        pause = float(row["commit_pause_ns"])
        send_index = int(row["send_index_after_publish"])
        send_latency = float(row["send_latency_ns"])
        cache_hit = _bool(row["cache_hit"], "cache_hit")
        target_ok = _bool(row["target_ok"], "target_ok")

        if (
            not math.isfinite(pause)
            or pause <= 0
            or not math.isfinite(send_latency)
            or send_latency <= 0
        ):
            raise ValueError("latencies must be finite and positive")
        if send_index < 0:
            raise ValueError("send_index_after_publish must be nonnegative")

        identity = (
            scenario,
            variant,
            process_id,
            publication_id,
            send_index,
        )
        if identity in seen:
            raise ValueError("duplicate publication/send observation")
        seen.add(identity)

        groups[(scenario, variant)].append(
            {
                "process_id": process_id,
                "publication_id": publication_id,
                "commit_pause_ns": pause,
                "send_index": send_index,
                "send_latency_ns": send_latency,
                "cache_hit": cache_hit,
                "target_ok": target_ok,
            }
        )

    if not groups:
        raise ValueError("no publication recovery observations")

    output = {}
    for (scenario, variant), observations in sorted(groups.items()):
        processes = {
            str(observation["process_id"])
            for observation in observations
        }
        if len(processes) < 2:
            raise ValueError(
                f"{scenario}/{variant} requires at least two processes"
            )

        publication_pauses: dict[tuple[str, str], float] = {}
        for observation in observations:
            key = (
                str(observation["process_id"]),
                str(observation["publication_id"]),
            )
            pause = float(observation["commit_pause_ns"])
            previous = publication_pauses.get(key)
            if previous is not None and previous != pause:
                raise ValueError(
                    "commit_pause_ns differs within one publication"
                )
            publication_pauses[key] = pause

        recovery = defaultdict(list)
        for observation in observations:
            recovery[int(observation["send_index"])].append(observation)

        recovery_curve = {}
        for send_index, entries in sorted(recovery.items()):
            latencies = [
                float(entry["send_latency_ns"])
                for entry in entries
            ]
            recovery_curve[str(send_index)] = {
                "observations": len(entries),
                "processes": len(
                    {
                        str(entry["process_id"])
                        for entry in entries
                    }
                ),
                "latency_ns_median": statistics.median(latencies),
                "latency_ns_p95": _quantile(latencies, 0.95),
                "cache_hit_rate": sum(
                    1 for entry in entries if entry["cache_hit"]
                )
                / len(entries),
                "target_failures": sum(
                    1 for entry in entries if not entry["target_ok"]
                ),
            }

        pauses = list(publication_pauses.values())
        output[f"{scenario}/{variant}"] = {
            "scenario": scenario,
            "variant": variant,
            "independent_processes": len(processes),
            "publications": len(publication_pauses),
            "commit_pause_ns": {
                "median": statistics.median(pauses),
                "p95": _quantile(pauses, 0.95),
                "max": max(pauses),
            },
            "recovery_curve_by_send_index": recovery_curve,
            "target_failures": sum(
                1
                for observation in observations
                if not observation["target_ok"]
            ),
            "scope": (
                "descriptive publication/recovery summary; repeated sends "
                "are not treated as independent process-level evidence"
            ),
        }

    return {"groups": output}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    args = parser.parse_args(argv)

    try:
        with args.samples.open(newline="") as handle:
            result = summarize_publication_recovery(
                csv.DictReader(handle)
            )
    except (OSError, ValueError, KeyError) as error:
        print(
            json.dumps(
                {
                    "status": "invalid-publication-recovery-samples",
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
