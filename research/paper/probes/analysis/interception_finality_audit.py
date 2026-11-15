"""Static production audit for target-selected interception finality.

The semantic surface row records whether an arm is final, but P3 requires that
the finality of the *actual target-selected arm* survive lowering and be checked
before handler entry. This audit makes that transport obligation explicit.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

from __future__ import annotations

from dataclasses import dataclass
import re


@dataclass(frozen=True)
class FinalityAuditResult:
    ready: bool
    reasons: tuple[str, ...]
    observations: tuple[str, ...]


def _balanced_block(source: str, marker: str) -> str | None:
    start = source.find(marker)
    if start < 0:
        return None
    brace = source.find("{", start)
    if brace < 0:
        return None
    depth = 0
    for index in range(brace, len(source)):
        char = source[index]
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return source[brace + 1 : index]
    return None


def audit_finality_transport(
    *,
    semantic_row_source: str,
    semantic_lowering_source: str,
    method_source: str,
    interception_source: str,
) -> FinalityAuditResult:
    reasons: list[str] = []
    observations: list[str] = []

    surface_arm = _balanced_block(
        semantic_row_source,
        "pub struct SurfaceRouteArm",
    )
    if surface_arm is None or "is_final" not in surface_arm:
        reasons.append("FINALITY_SEMANTIC_SURFACE_ARM_MISSING")
    else:
        observations.append("FINALITY_PRESENT_IN_SEMANTIC_SURFACE_ARM")

    lowering = _balanced_block(
        semantic_lowering_source,
        "pub struct RouteArmLoweringSpec",
    )
    if lowering is None:
        reasons.append("FINALITY_ROUTE_ARM_LOWERING_NOT_FOUND")
    elif "is_final" not in lowering:
        reasons.append("FINALITY_DROPPED_BY_ROUTE_ARM_LOWERING")
    else:
        observations.append("FINALITY_PRESENT_IN_ROUTE_ARM_LOWERING")

    method = _balanced_block(
        method_source,
        "pub struct MethodObject",
    )
    route_arm = _balanced_block(
        method_source,
        "pub struct RouteArmRuntime",
    )
    runtime_has_finality = any(
        block is not None and "is_final" in block
        for block in (method, route_arm)
    )
    if not runtime_has_finality:
        reasons.append("FINALITY_NOT_RETAINED_ON_RUNTIME_SELECTED_ARM")
    else:
        observations.append("FINALITY_RETAINED_ON_RUNTIME_SELECTED_ARM")

    deliver = _balanced_block(
        interception_source,
        "pub fn deliver_interception",
    )
    capture = _balanced_block(
        interception_source,
        "pub fn capture_intercepted_call",
    )
    finality_tokens = (
        "is_final",
        "target_final",
        "final_bypass",
    )
    if deliver is None:
        reasons.append("FINALITY_DELIVERY_FUNCTION_NOT_FOUND")
    elif not any(token in deliver for token in finality_tokens):
        reasons.append("FINALITY_NOT_CHECKED_BEFORE_HANDLER_DELIVERY")
    else:
        observations.append("FINALITY_CHECKED_BEFORE_HANDLER_DELIVERY")

    if capture is None:
        reasons.append("FINALITY_CAPTURE_FUNCTION_NOT_FOUND")
    elif not any(token in capture for token in finality_tokens):
        reasons.append("FINALITY_NOT_CLASSIFIED_DURING_INTERCEPTION_CAPTURE")
    else:
        observations.append("FINALITY_CLASSIFIED_DURING_INTERCEPTION_CAPTURE")

    # A source-Arm finality flag is not sufficient. The audited interception
    # path must expose evidence from the independently selected target arm.
    entry_target_terms = (
        "entry_target",
        "target_final",
        "selected_target_final",
    )
    if not any(term in interception_source for term in entry_target_terms):
        reasons.append("FINALITY_NO_ENTRY_TARGET_WITNESS_IN_INTERCEPTION_STATE")
    else:
        observations.append("FINALITY_ENTRY_TARGET_WITNESS_PRESENT")

    # Do not accept comments/spec text alone as the gate.
    if re.search(
        r"(?m)^\s*//.*final",
        interception_source,
        flags=re.IGNORECASE,
    ) and not any(
        token in (deliver or "") or token in (capture or "")
        for token in finality_tokens
    ):
        observations.append("FINALITY_COMMENT_WITHOUT_EXECUTABLE_GATE")

    return FinalityAuditResult(
        ready=not reasons,
        reasons=tuple(sorted(set(reasons))),
        observations=tuple(sorted(set(observations))),
    )
