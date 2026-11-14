"""Validate a frozen P23 benchmark protocol before measurements are acquired.

This validates preregistration completeness, not benchmark quality. A valid
protocol still requires human review of workload realism, hardware controls, and
statistical power.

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


def _unique_named_rows(
    value: Any,
    *,
    field: str,
    id_field: str,
    required_fields: tuple[str, ...],
) -> list[str]:
    errors: list[str] = []
    if not isinstance(value, list) or not value:
        return [f"{field} must be a nonempty list"]

    seen: set[str] = set()
    for index, row in enumerate(value):
        if not isinstance(row, dict):
            errors.append(f"{field}[{index}] must be an object")
            continue
        identity = row.get(id_field)
        if not _nonempty(identity):
            errors.append(f"{field}[{index}] missing {id_field}")
        elif identity in seen:
            errors.append(f"duplicate {field} identity: {identity}")
        else:
            seen.add(identity)
        for required in required_fields:
            if not _nonempty(row.get(required)):
                errors.append(
                    f"{field}[{index}] missing {required}"
                )
    return errors


def validate_protocol(document: dict[str, Any]) -> tuple[str, ...]:
    errors: list[str] = []

    if document.get("template_only") is True:
        errors.append("template_only benchmark protocol is not frozen")
    if document.get("status") != "FROZEN":
        errors.append("benchmark protocol status must be FROZEN")

    for field in (
        "protocol_revision",
        "source_revision",
        "runtime_configuration",
        "hardware_os_description",
        "warmup_policy",
        "stopping_rule",
        "block_definition",
        "allocation_counter",
        "memory_collection_boundary",
        "instrumentation_policy",
    ):
        if not _nonempty(document.get(field)):
            errors.append(f"missing required benchmark field: {field}")

    if not _iso_time(document.get("frozen_at")):
        errors.append("frozen_at must be an ISO-8601 timestamp")

    processes = document.get("independent_processes_per_variant")
    if (
        not isinstance(processes, int)
        or isinstance(processes, bool)
        or processes < 2
    ):
        errors.append(
            "independent_processes_per_variant must be an integer >= 2"
        )

    errors.extend(
        _unique_named_rows(
            document.get("workloads"),
            field="workloads",
            id_field="workload_id",
            required_fields=(
                "call_shape",
                "receiver_pattern",
                "argument_work",
                "target_oracle",
            ),
        )
    )
    errors.extend(
        _unique_named_rows(
            document.get("variants"),
            field="variants",
            id_field="variant_id",
            required_fields=(
                "description",
                "semantic_difference",
                "optimization_policy",
            ),
        )
    )

    update_patterns = document.get("update_patterns")
    if not isinstance(update_patterns, list) or not update_patterns:
        errors.append("update_patterns must be a nonempty list")
    elif any(not _nonempty(item) for item in update_patterns):
        errors.append("update_patterns contains an invalid value")
    elif len(set(update_patterns)) != len(update_patterns):
        errors.append("update_patterns must be unique")

    effects = document.get("preregistered_effects")
    if not isinstance(effects, list):
        errors.append("preregistered_effects must be a list")
    else:
        for index, row in enumerate(effects):
            if not isinstance(row, dict):
                errors.append(
                    f"preregistered_effects[{index}] must be an object"
                )
                continue
            for field in (
                "metric",
                "comparison",
                "analysis",
            ):
                if not _nonempty(row.get(field)):
                    errors.append(
                        f"preregistered_effects[{index}] missing {field}"
                    )

    unsupported = document.get("unsupported_paths")
    if not isinstance(unsupported, list):
        errors.append("unsupported_paths must be a list")
    elif any(not _nonempty(item) for item in unsupported):
        errors.append("unsupported_paths contains an invalid value")

    amendments = document.get("amendments")
    if not isinstance(amendments, list):
        errors.append("amendments must be a list")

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
                    "status": "invalid-benchmark-protocol",
                    "errors": [str(error)],
                },
                sort_keys=True,
            )
        )
        return 1

    if not isinstance(document, dict):
        errors = ("benchmark protocol must be one JSON object",)
    else:
        errors = validate_protocol(document)

    if errors:
        print(
            json.dumps(
                {
                    "status": "invalid-benchmark-protocol",
                    "errors": list(errors),
                },
                sort_keys=True,
            )
        )
        return 1

    print(
        json.dumps(
            {
                "status": "frozen-benchmark-protocol",
                "protocol_revision": document["protocol_revision"],
                "frozen_at": document["frozen_at"],
                "source_revision": document["source_revision"],
            },
            sort_keys=True,
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
