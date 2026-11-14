"""Validate the machine-readable P21 corpus preregistration.

The validator checks whether a protocol is sufficiently complete to authorize
sampling. It does not decide whether the chosen design is scientifically good;
that remains a human preregistration/review decision.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

import argparse
from datetime import datetime
import json
from pathlib import Path
import sys
from typing import Any


def _nonempty(value: Any) -> bool:
    return isinstance(value, str) and bool(value.strip())


def _iso_time(value: Any) -> bool:
    if not _nonempty(value):
        return False
    text = value.strip()
    if text.endswith("Z"):
        text = text[:-1] + "+00:00"
    try:
        datetime.fromisoformat(text)
    except ValueError:
        return False
    return True


def validate_protocol(document: dict[str, Any]) -> tuple[str, ...]:
    errors: list[str] = []

    if document.get("template_only") is True:
        errors.append("template_only protocol is not frozen for sampling")

    if document.get("status") != "FROZEN":
        errors.append("protocol status must be FROZEN before sampling")

    for field in (
        "protocol_revision",
        "research_question",
        "primary_endpoint",
        "parent_merge_policy",
        "enumeration_procedure",
        "eligibility_rule",
        "logical_change_deduplication",
        "workloads_and_retained_roots",
        "unavailable_timeout_handling",
    ):
        if not _nonempty(document.get(field)):
            errors.append(f"missing required protocol field: {field}")

    if not _iso_time(document.get("frozen_at")):
        errors.append("frozen_at must be an ISO-8601 timestamp")

    repositories = document.get("repositories")
    if not isinstance(repositories, list) or not repositories:
        errors.append("repositories must be a nonempty list")
    elif any(not _nonempty(item) for item in repositories):
        errors.append("repositories contains an invalid identity")

    ranges = document.get("revision_ranges")
    if not isinstance(ranges, list) or not ranges:
        errors.append("revision_ranges must be a nonempty list")
    else:
        for index, row in enumerate(ranges):
            if not isinstance(row, dict):
                errors.append(f"revision_ranges[{index}] must be an object")
                continue
            for field in ("repository", "start_revision", "end_revision"):
                if not _nonempty(row.get(field)):
                    errors.append(
                        f"revision_ranges[{index}] missing {field}"
                    )

    sampling = document.get("sampling")
    if not isinstance(sampling, dict):
        errors.append("sampling must be an object")
    else:
        mode = sampling.get("mode")
        if mode not in {"all", "seeded-random"}:
            errors.append("sampling.mode must be all or seeded-random")
        seed = sampling.get("seed")
        size = sampling.get("size")
        if mode == "seeded-random":
            if not isinstance(seed, int) or isinstance(seed, bool):
                errors.append("seeded-random sampling requires integer seed")
            if not isinstance(size, int) or isinstance(size, bool) or size <= 0:
                errors.append("seeded-random sampling requires positive size")
        if mode == "all" and size is not None:
            errors.append("sampling.size must be null for all-mode")
        if not _nonempty(sampling.get("stopping_rule")):
            errors.append("sampling.stopping_rule is required")

    review = document.get("review")
    if not isinstance(review, dict):
        errors.append("review must be an object")
    else:
        reviewers = review.get("reviewers")
        if not isinstance(reviewers, list) or len(reviewers) < 1:
            errors.append("review.reviewers must be a nonempty list")
        elif any(not _nonempty(item) for item in reviewers):
            errors.append("review.reviewers contains invalid identity")
        if review.get("blinded_to_gate_outcomes") is not True:
            errors.append(
                "review.blinded_to_gate_outcomes must be true for the frozen protocol"
            )
        fraction = review.get("double_review_fraction")
        if not isinstance(fraction, (int, float)) or isinstance(fraction, bool):
            errors.append("review.double_review_fraction must be numeric")
        elif fraction < 0 or fraction > 1:
            errors.append("review.double_review_fraction must be within [0,1]")
        if not _nonempty(review.get("adjudication_procedure")):
            errors.append("review.adjudication_procedure is required")

    policies = document.get("policies")
    if not isinstance(policies, list) or not policies:
        errors.append("policies must be a nonempty list")
    elif len(set(policies)) != len(policies):
        errors.append("policies must be unique")
    elif any(not _nonempty(item) for item in policies):
        errors.append("policies contains an invalid policy")

    for field in ("hypotheses", "practical_thresholds", "amendments"):
        value = document.get(field)
        if not isinstance(value, list):
            errors.append(f"{field} must be a list")

    return tuple(sorted(set(errors)))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("protocol", type=Path)
    args = parser.parse_args(argv)

    try:
        document = json.loads(args.protocol.read_text())
    except (OSError, json.JSONDecodeError) as error:
        print(
            json.dumps(
                {
                    "status": "invalid-corpus-protocol",
                    "errors": [str(error)],
                },
                sort_keys=True,
            )
        )
        return 1

    if not isinstance(document, dict):
        errors = ("protocol must be one JSON object",)
    else:
        errors = validate_protocol(document)

    if errors:
        print(
            json.dumps(
                {
                    "status": "invalid-corpus-protocol",
                    "errors": list(errors),
                },
                sort_keys=True,
            )
        )
        return 1

    print(
        json.dumps(
            {
                "status": "frozen-corpus-protocol",
                "protocol_revision": document["protocol_revision"],
                "frozen_at": document["frozen_at"],
            },
            sort_keys=True,
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
