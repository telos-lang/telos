"""Decision algebra and bounded-work accounting for the research model."""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum


class DecisionKind(Enum):
    ACCEPT = "accept"
    REJECT = "reject"
    UNKNOWN = "unknown"


class ReasonCode(Enum):
    WORLD_INVALID = "WORLD_INVALID"
    TYPE_UNIVERSE_CHANGED = "TYPE_UNIVERSE_CHANGED"
    GENERIC_UNIVERSE_CHANGED = "GENERIC_UNIVERSE_CHANGED"
    UNKNOWN_TYPE = "UNKNOWN_TYPE"
    UNKNOWN_GENERIC = "UNKNOWN_GENERIC"
    UNKNOWN_CONDITION = "UNKNOWN_CONDITION"
    RESOURCE_EXHAUSTED = "RESOURCE_EXHAUSTED"
    STALE_GENERATION = "STALE_GENERATION"
    CANCELLED = "CANCELLED"
    INJECTED_FAILURE = "INJECTED_FAILURE"

    CERT_EXACT_DOMAIN_MISMATCH = "CERT_EXACT_DOMAIN_MISMATCH"
    CERT_ENCODED_DOMAIN_MISMATCH = "CERT_ENCODED_DOMAIN_MISMATCH"
    CERT_DUPLICATE_EXACT_CALL = "CERT_DUPLICATE_EXACT_CALL"
    CERT_ENCODED_KEY_COLLISION = "CERT_ENCODED_KEY_COLLISION"

    UNCOVERED_TUPLE = "UNCOVERED_TUPLE"
    AMBIGUOUS_LEAST = "AMBIGUOUS_LEAST"
    RESULT_WIDENING = "RESULT_WIDENING"
    RECEIVER_PROVENANCE_MISMATCH = "RECEIVER_PROVENANCE_MISMATCH"
    ARGUMENT_DOMAIN_MISMATCH = "ARGUMENT_DOMAIN_MISMATCH"

    PROJECTION_WORLD_INVALID = "PROJECTION_WORLD_INVALID"
    PROJECTION_MISS = "PROJECTION_MISS"
    PROJECTION_AMBIGUOUS = "PROJECTION_AMBIGUOUS"
    PROJECTION_UNKNOWN = "PROJECTION_UNKNOWN"
    PROJECTION_BINDING_METADATA_MISSING = "PROJECTION_BINDING_METADATA_MISSING"
    PROJECTION_BINDING_METADATA_DUPLICATE = "PROJECTION_BINDING_METADATA_DUPLICATE"
    PROJECTION_KEY_COLLISION = "PROJECTION_KEY_COLLISION"

    DIRECT_TARGET_MISSING_OR_DUPLICATE = "DIRECT_TARGET_MISSING_OR_DUPLICATE"
    DIRECT_BINDING_CHANGED = "DIRECT_BINDING_CHANGED"
    DIRECT_BODY_CHANGED = "DIRECT_BODY_CHANGED"
    DIRECT_INLINE_BODY_CHANGED = "DIRECT_INLINE_BODY_CHANGED"
    ABSENCE_INVALIDATED = "ABSENCE_INVALIDATED"
    FINALITY_INVALIDATED = "FINALITY_INVALIDATED"

    DUPLICATE_CODE_ID = "DUPLICATE_CODE_ID"
    DUPLICATE_BODY_ID = "DUPLICATE_BODY_ID"
    BODY_NOT_FOUND = "BODY_NOT_FOUND"
    BODY_DIGEST_MISMATCH = "BODY_DIGEST_MISMATCH"
    BODY_NOT_TYPED = "BODY_NOT_TYPED"
    BODY_LINK_MISMATCH = "BODY_LINK_MISMATCH"
    DEPENDENCY_NOT_REGISTERED = "DEPENDENCY_NOT_REGISTERED"

    OPERAND_NOT_AVAILABLE = "OPERAND_NOT_AVAILABLE"
    CAPTURE_NOT_CERTIFIED = "CAPTURE_NOT_CERTIFIED"
    CAPTURE_WORLD_REJECTED = "CAPTURE_WORLD_REJECTED"
    INVOCATION_TARGET_MISSING = "INVOCATION_TARGET_MISSING"
    INVOCATION_BODY_MISSING = "INVOCATION_BODY_MISSING"
    RETURN_BOUND_VIOLATION = "RETURN_BOUND_VIOLATION"
    DYNAMIC_RESULT_MISMATCH = "DYNAMIC_RESULT_MISMATCH"

    ARTIFACT_SCHEMA_UNSUPPORTED = "ARTIFACT_SCHEMA_UNSUPPORTED"
    ARTIFACT_TOO_LARGE = "ARTIFACT_TOO_LARGE"
    ARTIFACT_MALFORMED = "ARTIFACT_MALFORMED"
    ARTIFACT_DIGEST_MISMATCH = "ARTIFACT_DIGEST_MISMATCH"
    ARTIFACT_DUPLICATE_ID = "ARTIFACT_DUPLICATE_ID"
    ARTIFACT_DEPENDENCY_INCOMPLETE = "ARTIFACT_DEPENDENCY_INCOMPLETE"

    PROXY_MEMBER_NOT_EXPOSED = "PROXY_MEMBER_NOT_EXPOSED"
    PROXY_DUPLICATE_MEMBER = "PROXY_DUPLICATE_MEMBER"
    PROXY_RESULT_MISMATCH = "PROXY_RESULT_MISMATCH"
    PROCEED_ALREADY_CONSUMED = "PROCEED_ALREADY_CONSUMED"

    ELABORATION_TYPE_ERROR = "ELABORATION_TYPE_ERROR"
    ELABORATION_CALL_REJECTED = "ELABORATION_CALL_REJECTED"


@dataclass(frozen=True)
class Decision:
    kind: DecisionKind
    reasons: tuple[str, ...] = ()

    @property
    def accepted(self) -> bool:
        return self.kind is DecisionKind.ACCEPT

    @classmethod
    def accept(cls) -> "Decision":
        return cls(DecisionKind.ACCEPT, ())

    @classmethod
    def reject(cls, *reasons: str | ReasonCode) -> "Decision":
        return cls(
            DecisionKind.REJECT,
            _normalize_reasons(reasons),
        )

    @classmethod
    def unknown(cls, *reasons: str | ReasonCode) -> "Decision":
        return cls(
            DecisionKind.UNKNOWN,
            _normalize_reasons(reasons),
        )


@dataclass
class WorkBudget:
    """Optional deterministic work budget.

    A remaining value of None means unbounded work. Budget exhaustion is
    represented by Unknown(RESOURCE_EXHAUSTED) by callers; it is never
    acceptance.
    """

    remaining: int | None = None
    consumed: int = 0

    def consume(self, units: int = 1) -> bool:
        if units < 0:
            raise ValueError("budget units must be nonnegative")
        if self.remaining is not None and self.remaining < units:
            return False
        if self.remaining is not None:
            self.remaining -= units
        self.consumed += units
        return True


def _normalize_reasons(reasons: tuple[str | ReasonCode, ...]) -> tuple[str, ...]:
    values = [
        reason.value if isinstance(reason, ReasonCode) else reason
        for reason in reasons
    ]
    return tuple(sorted(set(values)))


def combine_decisions(decisions: tuple[Decision, ...]) -> Decision:
    """Combine independent checks, preferring definite rejection over unknown."""

    rejected: list[str] = []
    unknown: list[str] = []
    for decision in decisions:
        if decision.kind is DecisionKind.REJECT:
            rejected.extend(decision.reasons)
        elif decision.kind is DecisionKind.UNKNOWN:
            unknown.extend(decision.reasons)
    if rejected:
        return Decision.reject(*rejected)
    if unknown:
        return Decision.unknown(*unknown)
    return Decision.accept()
