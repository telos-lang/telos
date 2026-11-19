"""Validate authored multi-phase typed-interception production plans.

These plans cover experiments that are not one invocation lifecycle: live-world
publication, handler replacement, explicit-forward authority and artifact
round-trip. Validation checks preregistration structure only; it is not runtime
or implementation evidence.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import sys
from typing import Any


SCHEMA_VERSION = 1

KIND_REQUIREMENTS = {
    "live_proceed_world": {
        "retain_proceed",
        "publish_compatible_world",
        "invoke_after_compatible_publication",
        "reject_incompatible_world_while_live",
        "release_proceed",
        "publish_after_release",
    },
    "live_handler_override": {
        "create_proxy",
        "invoke_before_override",
        "publish_or_activate_override",
        "invoke_after_override",
    },
    "explicit_forward_authority": {
        "create_hidden_target_proxy",
        "attempt_forward_with_hidden_grant_only",
        "add_explicit_target_grant",
        "attempt_forward_with_explicit_grant",
    },
    "artifact_roundtrip": {
        "compile_proxy_creation",
        "serialize_artifact",
        "load_artifact",
        "invoke_loaded_proxy",
    },
    "structural_surface_selection": {
        "create_structural_surface_proxy",
        "add_hidden_target_extra_route",
        "invoke_surface_route",
    },
}

REQUIRED_OBSERVATIONS = {
    "live_proceed_world": {
        "compatible_publication_accepted",
        "proceed_observes_new_specialization",
        "incompatible_publication_rejected_while_live",
        "publication_accepted_after_release",
        "released_proceed_cannot_resume",
    },
    "live_handler_override": {
        "pre_override_handler_observed",
        "post_override_handler_observed",
        "post_override_send_uses_live_requirement_resolution",
    },
    "explicit_forward_authority": {
        "hidden_creator_grant_does_not_authorize_explicit_forward",
        "explicit_target_grant_authorizes_matching_forward",
    },
    "artifact_roundtrip": {
        "proxy_creation_is_portable",
        "loaded_proxy_preserves_surface_and_handler_requirement",
        "loaded_proxy_invocation_matches_source_execution",
    },
    "structural_surface_selection": {
        "selection_is_bounded_by_promised_surface",
        "hidden_target_extra_route_is_not_selected",
    },
}


class PlanError(ValueError):
    pass


def _string_list(value: Any, where: str) -> list[str]:
    if not isinstance(value, list):
        raise PlanError(f"{where}: expected array")
    if any(not isinstance(item, str) or not item for item in value):
        raise PlanError(f"{where}: expected nonempty strings")
    return value


def validate_plan(document: dict[str, Any]) -> tuple[str, ...]:
    if document.get("schema_version") != SCHEMA_VERSION:
        raise PlanError(f"schema_version must be {SCHEMA_VERSION}")
    if document.get("template_only") is True:
        raise PlanError("plan is still template_only")
    if document.get("paper") != "typed-interception":
        raise PlanError("paper must be typed-interception")

    kind = document.get("scenario_kind")
    if kind not in KIND_REQUIREMENTS:
        raise PlanError("unknown scenario_kind")

    claims = _string_list(document.get("claim_ids"), "claim_ids")
    if not claims:
        raise PlanError("claim_ids must be nonempty")

    steps = _string_list(document.get("steps"), "steps")
    observations = _string_list(
        document.get("required_observations"),
        "required_observations",
    )
    forbidden = _string_list(
        document.get("forbidden_observations", []),
        "forbidden_observations",
    )
    _string_list(document.get("preconditions", []), "preconditions")

    missing_steps = KIND_REQUIREMENTS[kind] - set(steps)
    if missing_steps:
        raise PlanError(
            "missing required steps: " + ",".join(sorted(missing_steps))
        )

    missing_observations = REQUIRED_OBSERVATIONS[kind] - set(observations)
    if missing_observations:
        raise PlanError(
            "missing required observations: "
            + ",".join(sorted(missing_observations))
        )

    if set(observations) & set(forbidden):
        raise PlanError(
            "required and forbidden observations overlap"
        )

    return (
        f"{kind}:steps={len(steps)}:observations={len(observations)}",
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    args = parser.parse_args(argv)

    try:
        document = json.loads(args.plan.read_text(encoding="utf-8"))
        if not isinstance(document, dict):
            raise PlanError("top-level JSON must be an object")
        observations = validate_plan(document)
    except (OSError, json.JSONDecodeError, PlanError) as error:
        print(f"FAIL: {error}")
        return 1

    print("PASS")
    for observation in observations:
        print(observation)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
