"""Paired process-level timing summary. Authored but NOT RUN.

Input CSV: scenario,variant,process_id,pair_id,elapsed_ns,operations.
Variants must be baseline/candidate. Exactly one row per independent process.
Output is descriptive statistics and a paired bootstrap CI, never a pass gate.
"""
import argparse
import csv
import json
import math
import random
import statistics
from pathlib import Path


def quantile(values, probability):
    values = sorted(values)
    position = (len(values) - 1) * probability
    lower = int(position)
    upper = min(lower + 1, len(values) - 1)
    return values[lower] + (position - lower) * (values[upper] - values[lower])


def summarize(rows, resamples=10000, seed=20261113):
    if resamples < 100:
        raise ValueError("use at least 100 bootstrap resamples")
    groups, processes = {}, set()
    for row in rows:
        elapsed, operations = float(row["elapsed_ns"]), int(row["operations"])
        if not math.isfinite(elapsed) or elapsed <= 0 or operations <= 0:
            raise ValueError("time must be finite/positive; operations must be positive")
        if row["variant"] not in {"baseline", "candidate"}:
            raise ValueError("unknown variant")
        if row["process_id"] in processes:
            raise ValueError("duplicate process: aggregate within-process repetitions before analysis")
        processes.add(row["process_id"])
        group = groups.setdefault(row["scenario"], {})
        pair = group.setdefault(row["pair_id"], {})
        if row["variant"] in pair:
            raise ValueError("duplicate variant within matched pair")
        pair[row["variant"]] = elapsed / operations
    if not groups:
        raise ValueError("no observations")
    rng, output = random.Random(seed), {}
    for scenario in sorted(groups):
        pairs = groups[scenario]
        if len(pairs) < 2 or any(set(pair) != {"baseline", "candidate"} for pair in pairs.values()):
            raise ValueError("each scenario requires at least two complete matched process pairs")
        logs = [math.log(pair["candidate"] / pair["baseline"]) for _, pair in sorted(pairs.items())]
        distribution = [math.exp(statistics.mean(rng.choices(logs, k=len(logs)))) for _ in range(resamples)]
        output[scenario] = {
            "independent_pairs": len(logs), "candidate_over_baseline_geometric_mean": math.exp(statistics.mean(logs)),
            "paired_bootstrap_percentile_95_ci": [quantile(distribution, .025), quantile(distribution, .975)],
            "baseline_ns_per_op_median": statistics.median(pair["baseline"] for pair in pairs.values()),
            "candidate_ns_per_op_median": statistics.median(pair["candidate"] for pair in pairs.values()),
            "scope": "process-level paired ratios; not per-operation tail latency or a practical pass/fail verdict"}
    return {"seed": seed, "resamples": resamples, "scenarios": output}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    parser.add_argument("--resamples", type=int, default=10000)
    parser.add_argument("--seed", type=int, default=20261113)
    args = parser.parse_args()
    with args.samples.open(newline="") as handle:
        result = summarize(list(csv.DictReader(handle)), args.resamples, args.seed)
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
