"""Checked dynamic-result boundaries for paper P19.

The bounded core theorem assumes checked bodies and faithful runtime type tags.
This module models an explicit boundary for values produced by mechanisms that
are not justified by the source-body typing theorem: native code, reflection,
proxy forwarding, foreign callbacks, and serialized executables.

A trusted boundary is not reported as checked success. It receives a distinct
TRUSTED_UNCHECKED verdict and is outside the model's type-safety claim.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum

from .core import TypeGraph, TypeId
from .decisions import Decision, ReasonCode
from .machine import Value


class BoundaryKind(Enum):
    NATIVE = "native"
    REFLECTIVE = "reflective"
    PROXY_FORWARD = "proxy-forward"
    DYNAMIC_MESSAGE = "dynamic-message"
    FOREIGN_CALLBACK = "foreign-callback"
    SERIALIZED_EXECUTABLE = "serialized-executable"


class BoundaryPolicy(Enum):
    CHECKED = "checked"
    TRUSTED = "trusted"


class BoundaryVerdict(Enum):
    CHECKED_ACCEPT = "checked-accept"
    CHECKED_REJECT = "checked-reject"
    TRUSTED_UNCHECKED = "trusted-unchecked"


@dataclass(frozen=True)
class DynamicBoundary:
    boundary_id: str
    kind: BoundaryKind
    promised_type: TypeId
    policy: BoundaryPolicy = BoundaryPolicy.CHECKED


@dataclass(frozen=True)
class BoundaryResult:
    verdict: BoundaryVerdict
    value: Value
    decision: Decision | None
    typed_code_may_resume: bool
    theorem_covered: bool


@dataclass(frozen=True)
class TrustBoundaryRecord:
    boundary_id: str
    kind: str
    promised_type: str
    policy: str
    checked_facts: tuple[str, ...]
    unchecked_assumptions: tuple[str, ...]
    failure_mode: str


def check_dynamic_result(
    graph: TypeGraph,
    boundary: DynamicBoundary,
    value: Value,
) -> BoundaryResult:
    """Check one runtime-tagged value before typed code consumes it."""

    if boundary.policy is BoundaryPolicy.TRUSTED:
        return BoundaryResult(
            verdict=BoundaryVerdict.TRUSTED_UNCHECKED,
            value=value,
            decision=None,
            typed_code_may_resume=True,
            theorem_covered=False,
        )

    if boundary.promised_type not in graph.types:
        decision = Decision.reject(ReasonCode.UNKNOWN_TYPE)
        return BoundaryResult(
            verdict=BoundaryVerdict.CHECKED_REJECT,
            value=value,
            decision=decision,
            typed_code_may_resume=False,
            theorem_covered=True,
        )
    if value.type_id not in graph.types:
        decision = Decision.reject(ReasonCode.UNKNOWN_TYPE)
        return BoundaryResult(
            verdict=BoundaryVerdict.CHECKED_REJECT,
            value=value,
            decision=decision,
            typed_code_may_resume=False,
            theorem_covered=True,
        )

    if graph.is_subtype(value.type_id, boundary.promised_type):
        return BoundaryResult(
            verdict=BoundaryVerdict.CHECKED_ACCEPT,
            value=value,
            decision=Decision.accept(),
            typed_code_may_resume=True,
            theorem_covered=True,
        )

    decision = Decision.reject(ReasonCode.DYNAMIC_RESULT_MISMATCH)
    return BoundaryResult(
        verdict=BoundaryVerdict.CHECKED_REJECT,
        value=value,
        decision=decision,
        typed_code_may_resume=False,
        theorem_covered=True,
    )


def trust_boundary_record(
    boundary: DynamicBoundary,
) -> TrustBoundaryRecord:
    if boundary.policy is BoundaryPolicy.CHECKED:
        return TrustBoundaryRecord(
            boundary_id=boundary.boundary_id,
            kind=boundary.kind.value,
            promised_type=boundary.promised_type,
            policy=boundary.policy.value,
            checked_facts=(
                "runtime result tag is known",
                "runtime result tag is a subtype of promised type",
            ),
            unchecked_assumptions=(
                "runtime tag truthfully describes the value",
            ),
            failure_mode=ReasonCode.DYNAMIC_RESULT_MISMATCH.value,
        )

    return TrustBoundaryRecord(
        boundary_id=boundary.boundary_id,
        kind=boundary.kind.value,
        promised_type=boundary.promised_type,
        policy=boundary.policy.value,
        checked_facts=(),
        unchecked_assumptions=(
            "producer returns a value satisfying the promised type",
            "runtime tag truthfully describes the value",
        ),
        failure_mode="TRUSTED_ASSUMPTION_VIOLATION_OUTSIDE_MODEL",
    )
