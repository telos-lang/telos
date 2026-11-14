"""Summarize P21 corpus records without hiding exclusions or unavailable cases.

Input CSV columns are defined by evidence/corpus-records.csv. The summary keeps
candidate eligibility and gate verdicts separate. It reports an acceptance rate
only for replayable behavior-only records under one selected policy; it does
not infer independent semantic compatibility from the gate's own verdict.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

import argparse
from collections import Counter
import csv
import json
import math
from pathlib import Path
import sys
from typing import Iterable


ELIGIBILITY = {
    "behavior-only",
    "new-type-hierarchy",
    "layout-state-migration",
    "infrastructure-only",
    "unreadable-unbuildable",
    "mixed",
}

VERDICTS = {
    "accepted",
    "rejected-incompatible",
    "rejected-unknown",
    "requires-recompile",
    "outside-model",
    "unavailable",
}


def wilson_interval(
    successes: int,
    total: int,
    *,
    z: float = 1.959963984540054,
) -> tuple[float, float] | None:
    if total < 0 or successes < 0 or successes > total:
        raise ValueError("invalid binomial counts")
    if total == 0:
        return None

    p = successes / total
    z2 = z * z
    denominator = 1 + z2 / total
    center = (p + z2 / (2 * total)) / denominator
    radius = (
        z
        * math.sqrt(
            (p * (1 - p) / total)
            + (z2 / (4 * total * total))
        )
        / denominator
    )
    # The Wilson bounds are exactly 0 and 1 at the boundary counts; floating
    # point leaves 1 ulp of residue there, so pin them.
    lower = 0.0 if successes == 0 else max(0.0, center - radius)
    upper = 1.0 if successes == total else min(1.0, center + radius)
    return (lower, upper)


def _required(row, field: str) -> str:
    value = row.get(field, "")
    if not isinstance(value, str) or not value.strip():
        raise ValueError(f"missing required corpus field: {field}")
    return value.strip()


def _candidate_identity(row) -> tuple[str, str, str, str, str]:
    return (
        _required(row, "repository"),
        _required(row, "parent_revision"),
        _required(row, "candidate_revision"),
        row.get("logical_change_id", "").strip(),
        _required(row, "eligibility"),
    )


def summarize_corpus(
    rows: Iterable[dict[str, str]],
    *,
    policy: str = "semantic-certificate",
) -> dict[str, object]:
    rows = list(rows)
    if not rows:
        raise ValueError("no corpus records")

    by_candidate: dict[str, tuple[str, str, str, str, str]] = {}
    seen_policy_rows: set[tuple[str, str]] = set()
    selected: list[dict[str, str]] = []

    for row in rows:
        candidate_id = _required(row, "candidate_id")
        eligibility = _required(row, "eligibility")
        if eligibility not in ELIGIBILITY:
            raise ValueError(
                f"unknown eligibility {eligibility!r} for {candidate_id}"
            )

        _required(row, "reviewer_classification")
        _required(row, "raw_evidence_path")
        if (
            eligibility != "behavior-only"
            and not row.get("exclusion_reason", "").strip()
        ):
            raise ValueError(
                f"{eligibility} requires exclusion_reason for {candidate_id}"
            )

        identity = _candidate_identity(row)
        previous = by_candidate.get(candidate_id)
        if previous is not None and previous != identity:
            raise ValueError(
                f"inconsistent candidate metadata for {candidate_id}"
            )
        by_candidate[candidate_id] = identity

        row_policy = _required(row, "policy")
        key = (candidate_id, row_policy)
        if key in seen_policy_rows:
            raise ValueError(
                f"duplicate candidate/policy row: {candidate_id}/{row_policy}"
            )
        seen_policy_rows.add(key)

        verdict = _required(row, "verdict")
        if verdict not in VERDICTS:
            raise ValueError(
                f"unknown verdict {verdict!r} for {candidate_id}/{row_policy}"
            )

        if verdict in {
            "rejected-incompatible",
            "rejected-unknown",
            "requires-recompile",
            "outside-model",
            "unavailable",
        } and not row.get("reason", "").strip():
            raise ValueError(
                f"{verdict} requires reason for {candidate_id}/{row_policy}"
            )

        if row_policy == policy:
            selected.append(row)

    if not selected:
        raise ValueError(f"no records for policy {policy!r}")

    eligibility_counts = Counter(
        identity[-1] for identity in by_candidate.values()
    )
    verdict_counts = Counter(row["verdict"].strip() for row in selected)
    reason_counts = Counter(
        row.get("reason", "").strip()
        for row in selected
        if row.get("reason", "").strip()
    )

    behavior_rows = [
        row
        for row in selected
        if row["eligibility"].strip() == "behavior-only"
    ]
    replayable_behavior = [
        row
        for row in behavior_rows
        if row["verdict"].strip() != "unavailable"
    ]
    accepted_behavior = [
        row
        for row in replayable_behavior
        if row["verdict"].strip() == "accepted"
    ]

    accepted = len(accepted_behavior)
    replayable = len(replayable_behavior)
    interval = wilson_interval(accepted, replayable)

    logical_ids = {
        identity[3]
        for identity in by_candidate.values()
        if identity[3]
    }

    return {
        "policy": policy,
        "sampled_commit_candidates": len(by_candidate),
        "logical_changes_with_ids": len(logical_ids),
        "eligibility_counts": dict(sorted(eligibility_counts.items())),
        "policy_candidate_rows": len(selected),
        "verdict_counts": dict(sorted(verdict_counts.items())),
        "reason_counts": dict(sorted(reason_counts.items())),
        "behavior_only_candidates": len(behavior_rows),
        "replayable_behavior_only_candidates": replayable,
        "accepted_behavior_only_candidates": accepted,
        "accepted_over_replayable_behavior_only": (
            accepted / replayable if replayable else None
        ),
        "wilson_95_interval": (
            list(interval) if interval is not None else None
        ),
        "compatibility_scope": (
            "gate verdicts only; independent semantic compatibility "
            "requires separate adjudication and is not inferred here"
        ),
        "unavailable_records_remain_in_funnel": True,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("records", type=Path)
    parser.add_argument(
        "--policy",
        default="semantic-certificate",
    )
    args = parser.parse_args(argv)

    try:
        with args.records.open(newline="") as handle:
            result = summarize_corpus(
                csv.DictReader(handle),
                policy=args.policy,
            )
    except (OSError, ValueError) as error:
        print(
            json.dumps(
                {
                    "status": "invalid-corpus-records",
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
