"""Deliberately unsound model variants used as mutation controls.

Nothing in this module is an alternative implementation. Each function removes
one safety condition so the local test suite can demonstrate a concrete
counterexample that distinguishes the intended semantics from the shortcut.
"""

from __future__ import annotations

from .core import (
    DispatchWorld,
    Selection,
    SelectionKind,
    _admitting_arms,
)
from .decisions import Decision, ReasonCode
from .semantic import ExactCall, StructuralCallCert


def select_source_order(
    world: DispatchWorld,
    call: ExactCall,
) -> Selection:
    """UNSOUND: choose the first admitting arm instead of the unique least."""

    if call.generic not in world.generic_descriptors:
        return Selection(SelectionKind.UNKNOWN)
    entry = world.entry(call.receiver, call.selector)
    if entry is None:
        return Selection(SelectionKind.MISS)
    admitted, has_unknown = _admitting_arms(
        world.graph,
        entry,
        call.dispatch_key(),
    )
    if has_unknown:
        return Selection(SelectionKind.UNKNOWN)
    if not admitted:
        return Selection(SelectionKind.MISS)
    return Selection(SelectionKind.SELECTED, admitted[0])


def check_call_without_result_covariance(
    world: DispatchWorld,
    cert: StructuralCallCert,
) -> Decision:
    """UNSOUND: enforce coverage/uniqueness but ignore the promised result."""

    if cert.formation_errors(world.graph):
        return Decision.reject(*cert.formation_errors(world.graph))
    for call in cert.exact_domain:
        selection = world.entry(call.receiver, call.selector)
        if selection is None:
            return Decision.reject(ReasonCode.UNCOVERED_TUPLE)

        from .semantic import select_exact_call

        selected = select_exact_call(world, call)
        if selected.kind is SelectionKind.MISS:
            return Decision.reject(ReasonCode.UNCOVERED_TUPLE)
        if selected.kind is SelectionKind.AMBIGUOUS:
            return Decision.reject(ReasonCode.AMBIGUOUS_LEAST)
        if selected.kind is SelectionKind.UNKNOWN:
            return Decision.unknown(ReasonCode.UNKNOWN_CONDITION)
    return Decision.accept()


def check_call_trusting_supplied_domain(
    world: DispatchWorld,
    cert: StructuralCallCert,
) -> Decision:
    """UNSOUND: iterate the supplied domain without recomputing exactness."""

    from .semantic import select_exact_call

    for call in cert.exact_domain:
        selected = select_exact_call(world, call)
        if selected.kind is SelectionKind.MISS:
            return Decision.reject(ReasonCode.UNCOVERED_TUPLE)
        if selected.kind is SelectionKind.AMBIGUOUS:
            return Decision.reject(ReasonCode.AMBIGUOUS_LEAST)
        if selected.kind is SelectionKind.UNKNOWN:
            return Decision.unknown(ReasonCode.UNKNOWN_CONDITION)
        if (
            selected.arm is not None
            and not world.graph.is_subtype(
                selected.arm.result,
                cert.result_bound,
            )
        ):
            return Decision.reject(ReasonCode.RESULT_WIDENING)
    return Decision.accept()
