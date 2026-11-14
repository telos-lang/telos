"""Deterministic P21 corpus sampling from a fully enumerated candidate manifest.

The sampler refuses to run unless the supplied protocol passes the frozen
preregistration validator. It never computes gate verdicts and never inspects
candidate diffs; selection is based only on immutable candidate identities and
the preregistered sampling mode/seed.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import random
import sys
from typing import Any

from .corpus_protocol import validate_protocol


MANIFEST_SCHEMA = 1


def _nonempty(value: Any) -> bool:
    return isinstance(value, str) and bool(value.strip())


def validate_candidate_manifest(
    document: dict[str, Any],
) -> tuple[str, ...]:
    errors: list[str] = []

    if document.get("schema") != MANIFEST_SCHEMA:
        errors.append("unsupported candidate manifest schema")
    if not _nonempty(document.get("enumeration_id")):
        errors.append("candidate manifest requires enumeration_id")

    candidates = document.get("candidates")
    if not isinstance(candidates, list) or not candidates:
        errors.append("candidate manifest requires nonempty candidates")
        return tuple(sorted(set(errors)))

    candidate_ids: set[str] = set()
    revision_pairs: set[tuple[str, str, str]] = set()
    for index, row in enumerate(candidates):
        if not isinstance(row, dict):
            errors.append(f"candidates[{index}] must be an object")
            continue
        for field in (
            "candidate_id",
            "repository",
            "parent_revision",
            "candidate_revision",
        ):
            if not _nonempty(row.get(field)):
                errors.append(f"candidates[{index}] missing {field}")

        candidate_id = row.get("candidate_id")
        if _nonempty(candidate_id):
            if candidate_id in candidate_ids:
                errors.append(f"duplicate candidate_id: {candidate_id}")
            candidate_ids.add(candidate_id)

        repository = row.get("repository")
        parent = row.get("parent_revision")
        candidate = row.get("candidate_revision")
        if all(_nonempty(item) for item in (repository, parent, candidate)):
            pair = (repository, parent, candidate)
            if pair in revision_pairs:
                errors.append(
                    "duplicate repository/parent/candidate revision pair"
                )
            revision_pairs.add(pair)

        logical = row.get("logical_change_id")
        if logical is not None and not _nonempty(logical):
            errors.append(
                f"candidates[{index}] has invalid logical_change_id"
            )

    return tuple(sorted(set(errors)))


def sample_candidates(
    protocol: dict[str, Any],
    manifest: dict[str, Any],
) -> dict[str, Any]:
    protocol_errors = validate_protocol(protocol)
    if protocol_errors:
        raise ValueError(
            "protocol is not frozen: " + "; ".join(protocol_errors)
        )

    manifest_errors = validate_candidate_manifest(manifest)
    if manifest_errors:
        raise ValueError(
            "candidate manifest is invalid: " + "; ".join(manifest_errors)
        )

    allowed_repositories = set(protocol["repositories"])
    population = sorted(
        manifest["candidates"],
        key=lambda row: row["candidate_id"],
    )
    outside = sorted(
        {
            row["repository"]
            for row in population
            if row["repository"] not in allowed_repositories
        }
    )
    if outside:
        raise ValueError(
            "candidate manifest contains repositories outside protocol: "
            + ", ".join(outside)
        )

    sampling = protocol["sampling"]
    mode = sampling["mode"]
    if mode == "all":
        selected = list(population)
        seed = None
    else:
        size = sampling["size"]
        if size > len(population):
            raise ValueError(
                "requested sample size exceeds enumerated population"
            )
        seed = sampling["seed"]
        selected = random.Random(seed).sample(population, size)

    return {
        "schema": 1,
        "artifact": "p21-corpus-sample",
        "protocol_revision": protocol["protocol_revision"],
        "protocol_frozen_at": protocol["frozen_at"],
        "enumeration_id": manifest["enumeration_id"],
        "population_size": len(population),
        "sampling_mode": mode,
        "seed": seed,
        "sample_size": len(selected),
        "candidates": [
            {
                **row,
                "sample_order": index,
            }
            for index, row in enumerate(selected)
        ],
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("protocol", type=Path)
    parser.add_argument("manifest", type=Path)
    args = parser.parse_args(argv)

    try:
        protocol = json.loads(args.protocol.read_text())
        manifest = json.loads(args.manifest.read_text())
        if not isinstance(protocol, dict) or not isinstance(manifest, dict):
            raise ValueError("protocol and manifest must each be one JSON object")
        result = sample_candidates(protocol, manifest)
    except (OSError, json.JSONDecodeError, ValueError) as error:
        print(
            json.dumps(
                {
                    "status": "sampling-refused",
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
