"""Finite transformed-stack result-boundary certificate (P3, TI-P6T).

A static certificate over constructed mediation events, separate from the
operational stack driver.  It checks the two result channels of every mapped
frame without confusing them (``formal/TypedInterceptionTransformedStack.v``):

1. a child proxy returns into the enclosing Proceed, so every value it can
   deliver must refine the enclosing retained *source* arm result; and
2. the enclosing handler later returns through its own selected exposed arm
   (``FR(Source.Result)``) into its caller site.

The child's caller site is the enclosing source arm (PROXY-STACK-SITE), and the
enclosing target surface is the child's exposed surface (PROXY-STACK-MAPPED).
No outer layer looks at the child's source surface or provenance.
"""

from __future__ import annotations

from dataclasses import dataclass

from .core import TypeId
from .interception import SiteMode, site_from_arm
from .interception_machine import MediationEvent, event_well_formed


@dataclass(frozen=True)
class TransformedStackCheck:
    ok: bool
    reasons: tuple[str, ...] = ()


def check_transformed_stack_boundaries(
    events: tuple[MediationEvent, ...],
) -> TransformedStackCheck:
    """Check every Site handoff and every child-to-Proceed return boundary."""

    reasons: list[str] = []
    if not events:
        return TransformedStackCheck(False, ("STACK_EMPTY",))

    graph = events[0].graph
    generic_universe = events[0].spec.source_world.generic_descriptors

    for depth, event in enumerate(events):
        for failure in event_well_formed(event):
            reasons.append(f"FRAME_{depth}_{failure}")
        if event.spec.source_world.graph != graph:
            reasons.append(f"FRAME_{depth}_TYPE_UNIVERSE_MISMATCH")
        if event.spec.target_world.graph != graph:
            reasons.append(f"FRAME_{depth}_TARGET_TYPE_UNIVERSE_MISMATCH")
        if event.spec.source_world.generic_descriptors != generic_universe:
            reasons.append(f"FRAME_{depth}_GENERIC_UNIVERSE_MISMATCH")

        if depth == 0:
            continue

        outer = events[depth - 1]
        expected = site_from_arm(outer.source)
        site = event.site

        if outer.spec.target_world != event.exposed_world:
            reasons.append(f"LINK_{depth}_SURFACE_MISMATCH")
        if site.selector != expected.selector:
            reasons.append(f"LINK_{depth}_SELECTOR_MISMATCH")
        if site.generic != expected.generic:
            reasons.append(f"LINK_{depth}_GENERIC_MISMATCH")
        if site.arguments != expected.arguments:
            reasons.append(f"LINK_{depth}_ARGUMENT_MISMATCH")
        if site.result != expected.result:
            reasons.append(f"LINK_{depth}_SOURCE_RESULT_MISMATCH")
        if event.mode is not SiteMode.PROVEN:
            reasons.append(f"LINK_{depth}_INNER_SITE_NOT_PROVEN")

        # The child delivers inside its own selected exposed arm.  That arm,
        # not the enclosing mapped handler bound, must refine the enclosing
        # source arm the Proceed retains.
        if not graph.is_subtype(event.exposed.result, outer.source.result):
            reasons.append(
                f"LINK_{depth}_INNER_EXPOSED_OUTSIDE_OUTER_SOURCE_ARM"
            )

    return TransformedStackCheck(not reasons, tuple(sorted(set(reasons))))


def transformed_stack_outer_result_safe(
    events: tuple[MediationEvent, ...],
    actual_outer_return: TypeId,
) -> bool:
    """Check an explicit *outer handler return*, not a naked inner result.

    An inner result can resume the outer handler but must not be presented as
    the outer mapped return unless it lies inside the outer exposed arm.
    """

    checked = check_transformed_stack_boundaries(events)
    outer = events[0] if events else None
    return (
        checked.ok
        and outer is not None
        and outer.graph.is_subtype(actual_outer_return, outer.exposed.result)
        and outer.graph.is_subtype(actual_outer_return, outer.site.result)
    )
