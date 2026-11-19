"""Audit preregistered typed-interception future evidence coverage.

This is a static planning audit. It checks that the required schema-3 manifests
and multi-phase experiment plans exist and validate. It does not inspect or
execute production Telos code and cannot promote any implementation claim.
"""

from __future__ import annotations

from dataclasses import dataclass
import json
from pathlib import Path

from research.paper.probes.evidence.validate_typed_interception_experiment_plan import (
    PlanError,
    validate_plan,
)
from research.paper.probes.evidence.validate_typed_interception_manifest import (
    validate_manifest,
)
from research.paper.probes.runtime.interception_trace_oracle import TraceError


REQUIRED_MANIFESTS = frozenset(
    {
        "site-arm-pack-separation.json",
        "transform-nonidentity-fa.json",
        "mapped-provenance-collision.json",
        "rest-exact-selectors.json",
        "checked-boundary.json",
        "proceed-more-specific.json",
        "generic-transformed-family.json",
        "transformed-stack.json",
    }
)

REQUIRED_EXPERIMENTS = frozenset(
    {
        "live-proceed-world.json",
        "live-handler-override.json",
        "explicit-forward-authority.json",
        "artifact-roundtrip.json",
        "structural-surface-selection.json",
    }
)


@dataclass(frozen=True)
class FutureEvidenceAudit:
    manifests_complete: bool
    experiments_complete: bool
    manifest_count: int
    experiment_count: int
    reasons: tuple[str, ...]


def _load_json(path: Path) -> dict[str, object]:
    document = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(document, dict):
        raise ValueError("top-level JSON must be an object")
    return document


def audit_checkout(root: Path) -> FutureEvidenceAudit:
    reasons: list[str] = []

    manifests_dir = (
        root
        / "research/paper/probes/evidence/future-manifests"
    )
    experiments_dir = (
        root
        / "research/paper/probes/evidence/future-experiments"
    )

    manifest_paths = {
        path.name: path
        for path in manifests_dir.glob("*.json")
    }
    experiment_paths = {
        path.name: path
        for path in experiments_dir.glob("*.json")
    }

    missing_manifests = REQUIRED_MANIFESTS - set(manifest_paths)
    if missing_manifests:
        reasons.append(
            "FUTURE_MANIFESTS_MISSING:"
            + ",".join(sorted(missing_manifests))
        )

    missing_experiments = REQUIRED_EXPERIMENTS - set(experiment_paths)
    if missing_experiments:
        reasons.append(
            "FUTURE_EXPERIMENTS_MISSING:"
            + ",".join(sorted(missing_experiments))
        )

    for name in sorted(REQUIRED_MANIFESTS & set(manifest_paths)):
        try:
            validate_manifest(_load_json(manifest_paths[name]))
        except (OSError, json.JSONDecodeError, ValueError, TraceError) as error:
            reasons.append(f"FUTURE_MANIFEST_INVALID:{name}:{error}")

    for name in sorted(REQUIRED_EXPERIMENTS & set(experiment_paths)):
        try:
            validate_plan(_load_json(experiment_paths[name]))
        except (OSError, json.JSONDecodeError, ValueError, PlanError) as error:
            reasons.append(f"FUTURE_EXPERIMENT_INVALID:{name}:{error}")

    manifests_complete = not any(
        reason.startswith(("FUTURE_MANIFESTS_MISSING", "FUTURE_MANIFEST_INVALID"))
        for reason in reasons
    )
    experiments_complete = not any(
        reason.startswith(("FUTURE_EXPERIMENTS_MISSING", "FUTURE_EXPERIMENT_INVALID"))
        for reason in reasons
    )

    return FutureEvidenceAudit(
        manifests_complete=manifests_complete,
        experiments_complete=experiments_complete,
        manifest_count=len(manifest_paths),
        experiment_count=len(experiment_paths),
        reasons=tuple(sorted(set(reasons))),
    )
