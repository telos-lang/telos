"""Validate acquired typed-interception multi-phase experiment results.

The result record is distinct from preregistration and from the generic run
record. It binds one observed result to:

* the exact preregistered plan bytes (SHA-256);
* the exact execution/acquisition run record bytes (SHA-256);
* the same scenario/claim identity;
* one adjudication entry for every planned step and observation.

A PASS result requires every planned step to pass, every required observation
to be observed, every forbidden observation to be absent, and evidence
references for all of those adjudications. This validator checks evidence
integrity, not whether the production artifacts themselves are truthful.
"""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
from typing import Any

from .validate_run_record import validate_run_record
from .validate_typed_interception_experiment_plan import (
    PlanError,
    validate_plan,
)


SCHEMA_VERSION = 1
CLASSIFICATIONS = frozenset(
    {"PASS", "FAIL", "INCONCLUSIVE", "BLOCKED"}
)
STEP_STATES = frozenset(
    {"PASS", "FAIL", "INCONCLUSIVE", "BLOCKED"}
)


class ResultError(ValueError):
    pass


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _string_list(value: Any, where: str) -> list[str]:
    if not isinstance(value, list):
        raise ResultError(f"{where}: expected array")
    if any(not isinstance(item, str) or not item for item in value):
        raise ResultError(f"{where}: expected nonempty strings")
    return value


def _entry_map(
    value: Any,
    *,
    where: str,
    key: str,
) -> dict[str, dict[str, Any]]:
    if not isinstance(value, list):
        raise ResultError(f"{where}: expected array")
    result: dict[str, dict[str, Any]] = {}
    for index, entry in enumerate(value):
        if not isinstance(entry, dict):
            raise ResultError(f"{where}[{index}]: expected object")
        identity = entry.get(key)
        if not isinstance(identity, str) or not identity:
            raise ResultError(
                f"{where}[{index}].{key}: expected nonempty string"
            )
        if identity in result:
            raise ResultError(f"{where}: duplicate {key} {identity}")
        evidence = entry.get("evidence", [])
        _string_list(evidence, f"{where}[{index}].evidence")
        notes = entry.get("notes", "")
        if not isinstance(notes, str):
            raise ResultError(f"{where}[{index}].notes: expected string")
        result[identity] = entry
    return result


def _exact_keys(
    actual: set[str],
    expected: set[str],
    where: str,
) -> None:
    if actual != expected:
        missing = sorted(expected - actual)
        extra = sorted(actual - expected)
        raise ResultError(
            f"{where}: identity set mismatch: "
            f"missing={missing} extra={extra}"
        )


def validate_result(
    document: dict[str, Any],
    *,
    plan: dict[str, Any],
    plan_sha256: str,
    run_record: dict[str, Any],
    run_record_sha256: str,
) -> tuple[str, ...]:
    if document.get("schema_version") != SCHEMA_VERSION:
        raise ResultError(f"schema_version must be {SCHEMA_VERSION}")
    if document.get("template_only") is True:
        raise ResultError("result is still template_only")
    if document.get("paper") != "typed-interception":
        raise ResultError("paper must be typed-interception")

    try:
        validate_plan(plan)
    except PlanError as error:
        raise ResultError(f"bound plan is invalid: {error}") from error

    run_errors = validate_run_record(run_record)
    if run_errors:
        raise ResultError(
            "bound run record is invalid: " + "; ".join(run_errors)
        )
    if run_record.get("status") == "NOT_RUN":
        raise ResultError("bound run record is NOT_RUN")

    if document.get("scenario_kind") != plan.get("scenario_kind"):
        raise ResultError("scenario_kind does not match bound plan")

    claims = _string_list(document.get("claim_ids"), "claim_ids")
    plan_claims = _string_list(plan.get("claim_ids"), "plan.claim_ids")
    if claims != plan_claims:
        raise ResultError("claim_ids do not match bound plan")

    revision = document.get("repository_revision")
    if not isinstance(revision, str) or not revision:
        raise ResultError("repository_revision: expected nonempty string")
    if run_record.get("revision") != revision:
        raise ResultError(
            "repository_revision does not match bound run record"
        )

    recorded_plan_digest = document.get("plan_sha256")
    if recorded_plan_digest != plan_sha256:
        raise ResultError("plan_sha256 does not match bound plan bytes")
    recorded_run_digest = document.get("run_record_sha256")
    if recorded_run_digest != run_record_sha256:
        raise ResultError(
            "run_record_sha256 does not match bound run record bytes"
        )

    for path_field in ("plan_path", "run_record_path"):
        value = document.get(path_field)
        if not isinstance(value, str) or not value:
            raise ResultError(f"{path_field}: expected nonempty string")

    classification = document.get("classification")
    if classification not in CLASSIFICATIONS:
        raise ResultError("unknown classification")

    steps = _entry_map(
        document.get("steps"),
        where="steps",
        key="step",
    )
    required = _entry_map(
        document.get("required_observations"),
        where="required_observations",
        key="observation",
    )
    forbidden = _entry_map(
        document.get("forbidden_observations"),
        where="forbidden_observations",
        key="observation",
    )

    plan_steps = set(_string_list(plan.get("steps"), "plan.steps"))
    plan_required = set(
        _string_list(
            plan.get("required_observations"),
            "plan.required_observations",
        )
    )
    plan_forbidden = set(
        _string_list(
            plan.get("forbidden_observations", []),
            "plan.forbidden_observations",
        )
    )

    _exact_keys(set(steps), plan_steps, "steps")
    _exact_keys(
        set(required),
        plan_required,
        "required_observations",
    )
    _exact_keys(
        set(forbidden),
        plan_forbidden,
        "forbidden_observations",
    )

    for name, entry in steps.items():
        state = entry.get("status")
        if state not in STEP_STATES:
            raise ResultError(
                f"step {name}: invalid status {state!r}"
            )

    for where, entries in (
        ("required_observations", required),
        ("forbidden_observations", forbidden),
    ):
        for name, entry in entries.items():
            if not isinstance(entry.get("observed"), bool):
                raise ResultError(
                    f"{where} {name}: observed must be boolean"
                )

    reason = document.get("reason", "")
    if not isinstance(reason, str):
        raise ResultError("reason: expected string")

    if classification == "PASS":
        nonpassing_steps = sorted(
            name
            for name, entry in steps.items()
            if entry.get("status") != "PASS"
        )
        missing_required = sorted(
            name
            for name, entry in required.items()
            if entry.get("observed") is not True
        )
        observed_forbidden = sorted(
            name
            for name, entry in forbidden.items()
            if entry.get("observed") is True
        )
        if nonpassing_steps:
            raise ResultError(
                "PASS has non-PASS steps: "
                + ",".join(nonpassing_steps)
            )
        if missing_required:
            raise ResultError(
                "PASS is missing required observations: "
                + ",".join(missing_required)
            )
        if observed_forbidden:
            raise ResultError(
                "PASS observed forbidden observations: "
                + ",".join(observed_forbidden)
            )

        for where, entries in (
            ("step", steps),
            ("required observation", required),
            ("forbidden observation", forbidden),
        ):
            for name, entry in entries.items():
                if not entry.get("evidence"):
                    raise ResultError(
                        f"PASS {where} {name} needs evidence"
                    )

    elif classification == "FAIL":
        decisive = (
            any(
                entry.get("status") == "FAIL"
                for entry in steps.values()
            )
            or any(
                entry.get("observed") is False
                for entry in required.values()
            )
            or any(
                entry.get("observed") is True
                for entry in forbidden.values()
            )
        )
        if not decisive:
            raise ResultError(
                "FAIL needs a failed step, missing required observation, "
                "or observed forbidden observation"
            )
        if not reason:
            raise ResultError("FAIL requires reason")

    elif classification == "BLOCKED":
        if not any(
            entry.get("status") == "BLOCKED"
            for entry in steps.values()
        ):
            raise ResultError("BLOCKED requires a blocked step")
        if not reason:
            raise ResultError("BLOCKED requires reason")

    elif classification == "INCONCLUSIVE":
        if not reason:
            raise ResultError("INCONCLUSIVE requires reason")
        if (
            all(
                entry.get("status") == "PASS"
                for entry in steps.values()
            )
            and all(
                entry.get("observed") is True
                for entry in required.values()
            )
            and all(
                entry.get("observed") is False
                for entry in forbidden.values()
            )
        ):
            raise ResultError(
                "INCONCLUSIVE cannot describe a complete PASS observation set"
            )

    return (
        f"{document['scenario_kind']}:{classification}:"
        f"steps={len(steps)}:required={len(required)}:"
        f"forbidden={len(forbidden)}",
    )


def _load_object(path: Path, where: str) -> tuple[dict[str, Any], bytes]:
    data = path.read_bytes()
    try:
        document = json.loads(data)
    except json.JSONDecodeError as error:
        raise ResultError(f"{where}: invalid JSON: {error}") from error
    if not isinstance(document, dict):
        raise ResultError(f"{where}: top-level JSON must be object")
    return document, data


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("result", type=Path)
    parser.add_argument("--plan", required=True, type=Path)
    parser.add_argument("--run-record", required=True, type=Path)
    args = parser.parse_args(argv)

    try:
        result, _ = _load_object(args.result, "result")
        plan, plan_bytes = _load_object(args.plan, "plan")
        run_record, run_bytes = _load_object(
            args.run_record,
            "run record",
        )
        observations = validate_result(
            result,
            plan=plan,
            plan_sha256=sha256_bytes(plan_bytes),
            run_record=run_record,
            run_record_sha256=sha256_bytes(run_bytes),
        )
    except (OSError, ResultError) as error:
        print(f"FAIL: {error}")
        return 1

    print("PASS")
    for observation in observations:
        print(observation)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
