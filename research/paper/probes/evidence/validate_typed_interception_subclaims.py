"""Validate typed-interception conjunctive production subclaims.

The canonical JSON is deliberately stricter than prose: parent promotion to
CHECKED_IMPLEMENTATION requires every required child to be production-checked
and to satisfy the parent's full scope. FAILED parents must have an actually
failed child. The optional markdown cross-check prevents the cross-paper claim
ledger from silently over-promoting a parent.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
from typing import Any


SCHEMA_VERSION = 1
PARENTS = ("TI-P1", "TI-P2", "TI-P5C", "TI-P8")
PRODUCTION_STATES = frozenset(
    {
        "CHECKED_IMPLEMENTATION",
        "BLOCKED",
        "FAILED",
        "INCONCLUSIVE",
    }
)


class SubclaimError(ValueError):
    pass


def _object(value: Any, where: str) -> dict[str, Any]:
    if not isinstance(value, dict):
        raise SubclaimError(f"{where}: expected object")
    return value


def validate_status(document: dict[str, Any]) -> tuple[str, ...]:
    if document.get("schema_version") != SCHEMA_VERSION:
        raise SubclaimError(f"schema_version must be {SCHEMA_VERSION}")
    if document.get("paper") != "typed-interception":
        raise SubclaimError("paper must be typed-interception")
    if document.get("canonical_for_parent_promotion") is not True:
        raise SubclaimError("canonical_for_parent_promotion must be true")

    parents = _object(document.get("parents"), "parents")
    if set(parents) != set(PARENTS):
        missing = sorted(set(PARENTS) - set(parents))
        extra = sorted(set(parents) - set(PARENTS))
        raise SubclaimError(
            f"parent set mismatch: missing={missing} extra={extra}"
        )

    observations: list[str] = []
    for parent_id in PARENTS:
        parent = _object(parents[parent_id], f"parents.{parent_id}")
        state = parent.get("production_state")
        if state not in PRODUCTION_STATES:
            raise SubclaimError(
                f"{parent_id}: invalid production_state {state!r}"
            )

        required = parent.get("required_children")
        if (
            not isinstance(required, list)
            or not required
            or any(not isinstance(child, str) or not child for child in required)
            or len(set(required)) != len(required)
        ):
            raise SubclaimError(
                f"{parent_id}.required_children: expected unique nonempty strings"
            )

        children = _object(parent.get("children"), f"{parent_id}.children")
        if set(children) != set(required):
            missing = sorted(set(required) - set(children))
            extra = sorted(set(children) - set(required))
            raise SubclaimError(
                f"{parent_id}: child set mismatch: missing={missing} extra={extra}"
            )

        failed_children = 0
        checked_full_scope = 0
        for child_id in required:
            child = _object(children[child_id], f"{parent_id}.{child_id}")
            child_state = child.get("production_state")
            if child_state not in PRODUCTION_STATES:
                raise SubclaimError(
                    f"{child_id}: invalid production_state {child_state!r}"
                )
            scope_ok = child.get("parent_scope_satisfied")
            if not isinstance(scope_ok, bool):
                raise SubclaimError(
                    f"{child_id}.parent_scope_satisfied: expected boolean"
                )
            scope = child.get("scope")
            if not isinstance(scope, str) or not scope:
                raise SubclaimError(f"{child_id}.scope: expected nonempty string")
            blocker = child.get("blocker")
            if not isinstance(blocker, str):
                raise SubclaimError(f"{child_id}.blocker: expected string")

            if child_state == "CHECKED_IMPLEMENTATION" and scope_ok:
                checked_full_scope += 1
            if child_state == "FAILED":
                failed_children += 1
            if (
                child_state != "CHECKED_IMPLEMENTATION" or not scope_ok
            ) and not blocker:
                raise SubclaimError(
                    f"{child_id}: non-promotable child needs blocker text"
                )

        promotable = checked_full_scope == len(required)
        if state == "CHECKED_IMPLEMENTATION" and not promotable:
            raise SubclaimError(
                f"{parent_id}: parent promoted while required child is not "
                "CHECKED_IMPLEMENTATION at full parent scope"
            )
        if state == "FAILED" and failed_children == 0:
            raise SubclaimError(
                f"{parent_id}: FAILED parent has no FAILED child"
            )

        observations.append(
            f"{parent_id}:{state}:"
            f"{checked_full_scope}/{len(required)}-children-promotable"
        )

    return tuple(observations)


def _claim_ledger_row(
    claim_ledger: str,
    claim_id: str,
) -> str:
    prefix = f"| {claim_id} |"
    matches = [
        line
        for line in claim_ledger.splitlines()
        if line.startswith(prefix)
    ]
    if len(matches) != 1:
        raise SubclaimError(
            f"claim ledger: expected one row for {claim_id}, found {len(matches)}"
        )
    return matches[0]


def validate_claim_ledger_alignment(
    document: dict[str, Any],
    claim_ledger: str,
) -> tuple[str, ...]:
    """Reject cross-ledger parent over-promotion.

    This intentionally checks only production-state tokens in the final status
    cell. Detailed prose remains human-owned.
    """

    observations: list[str] = []
    parents = _object(document["parents"], "parents")
    for parent_id in PARENTS:
        expected = parents[parent_id]["production_state"]
        row = _claim_ledger_row(claim_ledger, parent_id)
        cells = [cell.strip() for cell in row.strip().strip("|").split("|")]
        if not cells:
            raise SubclaimError(f"claim ledger: malformed row {parent_id}")
        status_cell = cells[-1]

        found = [
            state
            for state in PRODUCTION_STATES
            if re.search(
                rf"\bproduction\s+{re.escape(state)}\b",
                status_cell,
            )
        ]
        if len(found) != 1:
            raise SubclaimError(
                f"claim ledger {parent_id}: expected one explicit production "
                f"state token in status cell, found={found}"
            )
        if found[0] != expected:
            raise SubclaimError(
                f"claim ledger {parent_id}: production {found[0]} "
                f"disagrees with canonical parent {expected}"
            )
        observations.append(f"{parent_id}:claim-ledger-aligned:{expected}")

    return tuple(observations)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("status", type=Path)
    parser.add_argument("--claim-ledger", type=Path)
    args = parser.parse_args(argv)

    try:
        document = json.loads(args.status.read_text(encoding="utf-8"))
        if not isinstance(document, dict):
            raise SubclaimError("top-level JSON must be an object")
        observations = list(validate_status(document))
        if args.claim_ledger is not None:
            observations.extend(
                validate_claim_ledger_alignment(
                    document,
                    args.claim_ledger.read_text(encoding="utf-8"),
                )
            )
    except (OSError, json.JSONDecodeError, SubclaimError) as error:
        print(f"FAIL: {error}")
        return 1

    print("PASS")
    for observation in observations:
        print(observation)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
