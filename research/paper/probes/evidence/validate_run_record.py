"""Validate paper probe run records before they can support claim status.

This validator checks evidence integrity, not semantic correctness. A valid PASS
record still requires scientific/reviewer interpretation. It prevents common
bookkeeping errors such as zero-test PASS, exit-only PASS, missing revision
identity, incomplete timestamps, or absent raw artifacts.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

import argparse
from datetime import datetime
import json
from pathlib import Path
import sys
from typing import Any


ALLOWED_STATUSES = {
    "PASS",
    "FAIL",
    "UNAVAILABLE",
    "BLOCKED",
    "INCONCLUSIVE",
    "NOT_RUN",
}


def _nonempty_string(value: Any) -> bool:
    return isinstance(value, str) and bool(value.strip())


def _parse_time(value: Any) -> datetime | None:
    if not _nonempty_string(value):
        return None
    text = value.strip()
    if text.endswith("Z"):
        text = text[:-1] + "+00:00"
    try:
        return datetime.fromisoformat(text)
    except ValueError:
        return None


def validate_run_record(document: dict[str, Any]) -> tuple[str, ...]:
    errors: list[str] = []
    status = document.get("status")

    if status not in ALLOWED_STATUSES:
        errors.append("status must be one of the declared evidence classifications")
        return tuple(errors)

    if not _nonempty_string(document.get("probe_id")) and status != "NOT_RUN":
        errors.append("executed/classified record requires probe_id")

    if not _nonempty_string(document.get("evidence_layer")) and status in {
        "PASS",
        "FAIL",
        "INCONCLUSIVE",
    }:
        errors.append("executed result requires evidence_layer")

    template_only = document.get("template_only")
    if template_only is True and status != "NOT_RUN":
        errors.append("template_only record cannot carry an executed classification")

    command = document.get("command")
    exit_status = document.get("exit_status")
    started_at = document.get("started_at")
    finished_at = document.get("finished_at")
    execution_claimed = any(
        value is not None
        for value in (
            command,
            exit_status,
            started_at,
            finished_at,
        )
    )

    if status == "PASS":
        execution_claimed = True

    if execution_claimed:
        for field in (
            "revision",
            "dirty_diff_identity",
            "command",
            "working_directory",
            "started_at",
            "finished_at",
        ):
            if not _nonempty_string(document.get(field)):
                errors.append(f"executed record requires {field}")

        if not isinstance(exit_status, int):
            errors.append("executed record requires integer exit_status")

        tools = document.get("tool_versions")
        if not isinstance(tools, dict) or not tools:
            errors.append("executed record requires nonempty tool_versions")

        raw = document.get("raw_artifacts")
        if not isinstance(raw, list) or not raw or any(
            not _nonempty_string(item) for item in raw
        ):
            errors.append(
                "executed record requires at least one preserved raw_artifact"
            )

        start = _parse_time(started_at)
        finish = _parse_time(finished_at)
        if start is None:
            errors.append("started_at must be ISO-8601")
        if finish is None:
            errors.append("finished_at must be ISO-8601")
        if start is not None and finish is not None:
            try:
                if finish < start:
                    errors.append("finished_at precedes started_at")
            except TypeError:
                errors.append(
                    "started_at and finished_at must use compatible timezone forms"
                )

    if status == "PASS":
        if exit_status != 0:
            errors.append("PASS requires exit_status == 0")

        count = document.get("selected_test_count")
        if count is not None:
            if not isinstance(count, int) or isinstance(count, bool):
                errors.append("selected_test_count must be an integer or null")
            elif count <= 0:
                errors.append("zero-test execution cannot be PASS")

        names = document.get("selected_test_names")
        if names is not None and not isinstance(names, list):
            errors.append("selected_test_names must be a list")
        elif isinstance(names, list):
            if any(not _nonempty_string(name) for name in names):
                errors.append("selected_test_names contains an invalid name")
            if count is not None and isinstance(count, int) and count != len(names):
                errors.append(
                    "selected_test_count must match selected_test_names length"
                )

    if status == "NOT_RUN":
        if execution_claimed:
            errors.append("NOT_RUN record must not contain execution fields")
        if exit_status is not None:
            errors.append("NOT_RUN record must not contain exit_status")

    if status in {"BLOCKED", "UNAVAILABLE", "INCONCLUSIVE", "FAIL"}:
        if not _nonempty_string(document.get("reason")):
            errors.append(f"{status} record requires a concrete reason")

    if status == "INCONCLUSIVE":
        count = document.get("selected_test_count")
        if isinstance(count, int) and count < 0:
            errors.append("selected_test_count cannot be negative")

    for list_field in (
        "selected_test_names",
        "negative_controls",
        "raw_artifacts",
        "scope_limitations",
    ):
        value = document.get(list_field)
        if value is not None and not isinstance(value, list):
            errors.append(f"{list_field} must be a list")

    return tuple(sorted(set(errors)))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("record", type=Path)
    args = parser.parse_args(argv)

    try:
        document = json.loads(args.record.read_text())
    except (OSError, json.JSONDecodeError) as error:
        print(
            json.dumps(
                {
                    "status": "invalid-evidence-record",
                    "errors": [str(error)],
                },
                sort_keys=True,
            )
        )
        return 1

    if not isinstance(document, dict):
        errors = ("run record must be one JSON object",)
    else:
        errors = validate_run_record(document)

    if errors:
        print(
            json.dumps(
                {
                    "status": "invalid-evidence-record",
                    "errors": list(errors),
                },
                sort_keys=True,
            )
        )
        return 1

    print(
        json.dumps(
            {
                "status": "valid-evidence-record",
                "classification": document["status"],
                "probe_id": document.get("probe_id"),
            },
            sort_keys=True,
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
