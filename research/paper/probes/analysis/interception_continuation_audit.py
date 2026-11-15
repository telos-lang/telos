"""Static audit for production nested Proceed continuation identity.

P3's runtime oracle needs a child invocation to identify the exact parent
Proceed whose target execution caused it. Frame depth is insufficient because
frame slots are reused and one handler activation can issue multiple Proceeds.

The current VM already has generation-stamped FrameToken. The missing production
instrumentation is a per-Proceed edge token, preferably:
    (fiber identity, handler FrameToken, monotonic/per-frame Proceed ordinal)

and a VM-local active target-drive stack that propagates that token into any
nested interception capture occurring while the target is synchronously driven.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

from __future__ import annotations

from dataclasses import dataclass
import re


@dataclass(frozen=True)
class ContinuationAuditResult:
    ready: bool
    reasons: tuple[str, ...]
    observations: tuple[str, ...]


def audit_continuation_identity(
    *,
    frame_source: str,
    vm_source: str,
    interception_source: str,
) -> ContinuationAuditResult:
    reasons: list[str] = []
    observations: list[str] = []

    if (
        "pub struct FrameToken" in frame_source
        and "pub frame_index: usize" in frame_source
        and "pub generation: u64" in frame_source
    ):
        observations.append("CONT_FRAME_TOKEN_GENERATION_STAMPED")
    else:
        reasons.append("CONT_FRAME_TOKEN_NOT_GENERATION_STAMPED")

    if "next_frame_generation" in vm_source:
        observations.append("CONT_VM_HAS_MONOTONIC_FRAME_GENERATION")
    else:
        reasons.append("CONT_VM_FRAME_GENERATION_SOURCE_MISSING")

    if "current_frame_token" in vm_source:
        observations.append("CONT_VM_CAN_CAPTURE_CURRENT_FRAME_TOKEN")
    else:
        reasons.append("CONT_VM_CURRENT_FRAME_TOKEN_MISSING")

    # Saved frame depth is a run-window delimiter, not a continuation identity.
    if re.search(
        r"let\s+frames\s*=\s*self\.frames\.len\(\)",
        interception_source,
    ) and "run_until(frames)" in interception_source:
        observations.append("CONT_INTERCEPTION_USES_FRAME_DEPTH_WINDOW")

    token_terms = (
        "proceed_trace_token",
        "continuation_id",
        "parent_proceed_token",
        "active_interception_proceed",
    )
    if not any(term in interception_source for term in token_terms):
        reasons.append("CONT_NO_PER_PROCEED_IDENTITY")
    else:
        observations.append("CONT_PER_PROCEED_IDENTITY_PRESENT")

    # A token must be made visible to nested capture while the selected target
    # is being driven. Merely emitting it at proceed_select is not enough.
    propagation_terms = (
        "active_interception_proceeds",
        "active_interception_proceed",
        "parent_proceed_token",
    )
    if not any(term in interception_source for term in propagation_terms):
        reasons.append("CONT_NO_PARENT_TOKEN_PROPAGATION_TO_NESTED_CAPTURE")
    else:
        observations.append("CONT_PARENT_TOKEN_PROPAGATION_PRESENT")

    # One frame can execute Proceed more than once. Require an ordinal/sequence
    # component rather than treating FrameToken as the whole edge identity.
    ordinal_terms = (
        "proceed_ordinal",
        "next_proceed",
        "proceed_seq",
        "proceed_sequence",
    )
    if not any(term in interception_source for term in ordinal_terms):
        reasons.append("CONT_NO_MULTI_PROCEED_DISAMBIGUATOR")
    else:
        observations.append("CONT_MULTI_PROCEED_DISAMBIGUATOR_PRESENT")

    return ContinuationAuditResult(
        ready=not reasons,
        reasons=tuple(sorted(set(reasons))),
        observations=tuple(sorted(set(observations))),
    )
