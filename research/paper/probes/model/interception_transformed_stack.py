"""Finite transformed-stack result-boundary correspondence (P3).

This checker is deliberately separate from the ordinary stack machine. It
checks whether an inner proxy's *entire caller-visible output contract* is
admissible as the enclosing Proceed return, without confusing an outer source
Arm result with its mapped handler result.

It is a finite static certificate, not an execution theorem or VM trace.
Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

from __future__ import annotations

from dataclasses import dataclass

from .core import TypeId
from .interception_machine import MachineContext


@dataclass(frozen=True)
class TransformedStackCheck:
    ok: bool
    reasons: tuple[str, ...] = ()


def check_transformed_stack_boundaries(
    contexts: tuple[MachineContext, ...],
) -> TransformedStackCheck:
    """Check every source-Site handoff and every mapped return boundary.

    The next proxy's source Site is the enclosing selected source Arm.
    Its caller output, however, may have undergone an inner result mapping.
    Every possible inner output must refine the outer *source* Arm result:
    Proceed supplies a target result to the outer handler, not a transformed
    result manufactured using the outer handler's own mapping.

    CallerResultRepresentation safety against a concrete Telos Result is a
    separate obligation; this function uses the semantic caller alternatives.
    """

    reasons: list[str] = []
    if not contexts:
        return TransformedStackCheck(False, ("STACK_EMPTY",))

    graph = contexts[0].spec.source_world.graph
    generic_universe = contexts[0].spec.source_world.generic_descriptors

    for depth, ctx in enumerate(contexts):
        if not ctx.invariant():
            reasons.append(f"FRAME_{depth}_INVALID")
        if ctx.spec.source_world.graph != graph:
            reasons.append(f"FRAME_{depth}_TYPE_UNIVERSE_MISMATCH")
        if ctx.spec.target_world.graph != graph:
            reasons.append(f"FRAME_{depth}_TARGET_TYPE_UNIVERSE_MISMATCH")
        if ctx.spec.source_world.generic_descriptors != generic_universe:
            reasons.append(f"FRAME_{depth}_GENERIC_UNIVERSE_MISMATCH")
        if ctx.spec.target_world.generic_descriptors != generic_universe:
            reasons.append(f"FRAME_{depth}_TARGET_GENERIC_UNIVERSE_MISMATCH")

        if depth == 0:
            continue

        outer = contexts[depth - 1]
        expected = outer.invocation.arm
        site = ctx.invocation.site

        if outer.spec.target_world != ctx.spec.source_world:
            reasons.append(f"LINK_{depth}_SURFACE_MISMATCH")
        if site.selector != expected.selector:
            reasons.append(f"LINK_{depth}_SELECTOR_MISMATCH")
        if site.generic != expected.generic:
            reasons.append(f"LINK_{depth}_GENERIC_MISMATCH")
        if site.arguments != expected.arguments:
            reasons.append(f"LINK_{depth}_ARGUMENT_MISMATCH")
        if site.result != expected.result:
            reasons.append(f"LINK_{depth}_SOURCE_RESULT_MISMATCH")

        # Do not use the outer transformed HandlerBound here: Proceed is
        # dynamically checked against the source Arm result.
        for bound in ctx.caller_result_bounds:
            if not graph.is_subtype(bound, expected.result):
                reasons.append(f"LINK_{depth}_INNER_OUTPUT_OUTSIDE_OUTER_ARM")

        # This is redundant when the context invariant and caller bounds are
        # sound, but deliberately retains the handler/Proceed distinction.
        if not graph.is_subtype(ctx.handler_result_bound, expected.result):
            reasons.append(f"LINK_{depth}_INNER_HANDLER_OUTSIDE_OUTER_ARM")

    return TransformedStackCheck(not reasons, tuple(sorted(set(reasons))))


def transformed_stack_outer_result_safe(
    contexts: tuple[MachineContext, ...],
    actual_outer_return: TypeId,
) -> bool:
    """Check an explicit *outer handler return*, not a naked inner result.

    An inner result can resume the outer handler but must not be presented as
    the outer mapped return without the outer handler's own return check.
    """

    checked = check_transformed_stack_boundaries(contexts)
    return (
        checked.ok
        and contexts[0].spec.source_world.graph.is_subtype(
            actual_outer_return,
            contexts[0].handler_result_bound,
        )
        and contexts[0].caller_accepts(actual_outer_return)
    )
