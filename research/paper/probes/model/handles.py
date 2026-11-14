"""Temporal handle semantics for the bounded behavior-world reference model.

This module models two frozen categories from paper P16:

* ExactMethodHandle retains the exact selected binding and body acquired in one
  world. Invocation never re-resolves that target.
* FrozenFamilySnapshot retains one immutable ProjectedWorld and resolves through
  that snapshot.

Ordinary virtual sends remain live and are modeled by machine.Send, which
captures the current world at each send. Proxies and Proceed continuations are
intentionally outside this module.
"""

from __future__ import annotations

from dataclasses import dataclass

from .decisions import Decision, ReasonCode
from .machine import (
    Body,
    Configuration,
    Evaluate,
    ReturnBound,
    Value,
    check_body,
)
from .projection import ProjectedWorld, ResolvedBinding
from .semantic import ExactCall


@dataclass(frozen=True)
class ExactMethodHandle:
    handle_id: str
    acquired_world_id: str
    exact_call: ExactCall
    binding: ResolvedBinding
    body: Body
    result_bound: str


@dataclass(frozen=True)
class FrozenFamilySnapshot:
    snapshot_id: str
    acquired_world: ProjectedWorld
    selector: str
    generic: str | None = None


@dataclass(frozen=True)
class HandleAcquisition:
    decision: Decision
    handle: ExactMethodHandle | None = None


@dataclass(frozen=True)
class SnapshotResolution:
    decision: Decision
    binding: ResolvedBinding | None = None


@dataclass(frozen=True)
class HandleInvocation:
    decision: Decision
    configuration: Configuration | None = None


def _find_body(
    configuration: Configuration,
    body_id: str,
) -> Body | None:
    matches = [
        body
        for body in configuration.bodies
        if body.body_id == body_id
    ]
    return matches[0] if len(matches) == 1 else None


def acquire_exact_method(
    configuration: Configuration,
    call: ExactCall,
    *,
    handle_id: str,
) -> HandleAcquisition:
    """Freeze the exact binding/body selected in the current projected world."""

    binding = configuration.root.current.resolved.resolve_exact(call)
    if binding is None:
        return HandleAcquisition(
            Decision.reject(ReasonCode.INVOCATION_TARGET_MISSING)
        )

    body = _find_body(configuration, binding.body_id)
    if body is None:
        return HandleAcquisition(
            Decision.reject(ReasonCode.INVOCATION_BODY_MISSING)
        )
    if body.body_digest != binding.body_digest:
        return HandleAcquisition(
            Decision.reject(ReasonCode.BODY_DIGEST_MISMATCH)
        )
    checked = check_body(configuration.root.current.resolved.graph, body)
    if not checked.accepted:
        return HandleAcquisition(checked)

    return HandleAcquisition(
        Decision.accept(),
        ExactMethodHandle(
            handle_id=handle_id,
            acquired_world_id=configuration.root.current.resolved.world_id,
            exact_call=call,
            binding=binding,
            body=body,
            result_bound=binding.result,
        ),
    )


def acquire_frozen_family(
    configuration: Configuration,
    *,
    snapshot_id: str,
    selector: str,
    generic: str | None = None,
) -> FrozenFamilySnapshot:
    return FrozenFamilySnapshot(
        snapshot_id=snapshot_id,
        acquired_world=configuration.root.current,
        selector=selector,
        generic=generic,
    )


def resolve_frozen(
    snapshot: FrozenFamilySnapshot,
    call: ExactCall,
) -> SnapshotResolution:
    if call.selector != snapshot.selector or call.generic != snapshot.generic:
        return SnapshotResolution(
            Decision.reject(ReasonCode.INVOCATION_TARGET_MISSING)
        )
    binding = snapshot.acquired_world.resolved.resolve_exact(call)
    if binding is None:
        return SnapshotResolution(
            Decision.reject(ReasonCode.INVOCATION_TARGET_MISSING)
        )
    return SnapshotResolution(Decision.accept(), binding)


def resolve_live(
    configuration: Configuration,
    call: ExactCall,
) -> SnapshotResolution:
    binding = configuration.root.current.resolved.resolve_exact(call)
    if binding is None:
        return SnapshotResolution(
            Decision.reject(ReasonCode.INVOCATION_TARGET_MISSING)
        )
    return SnapshotResolution(Decision.accept(), binding)


def invoke_exact_method(
    configuration: Configuration,
    handle: ExactMethodHandle,
    receiver: Value,
    arguments: tuple[Value, ...],
) -> HandleInvocation:
    """Enter the frozen body while keeping the invocation-time current root.

    This is the key temporal distinction: target selection/body identity are
    frozen by the handle, but any ordinary Send executed by that body will use
    the configuration's current root and therefore capture the invocation-time
    behavior world.
    """

    graph = configuration.root.current.resolved.graph
    if not graph.is_subtype(receiver.type_id, handle.body.receiver_bound):
        return HandleInvocation(
            Decision.reject(ReasonCode.ARGUMENT_DOMAIN_MISMATCH)
        )
    if len(arguments) != len(handle.body.argument_bounds):
        return HandleInvocation(
            Decision.reject(ReasonCode.ARGUMENT_DOMAIN_MISMATCH)
        )
    if any(
        not graph.is_subtype(value.type_id, bound)
        for value, bound in zip(arguments, handle.body.argument_bounds)
    ):
        return HandleInvocation(
            Decision.reject(ReasonCode.ARGUMENT_DOMAIN_MISMATCH)
        )

    bodies = configuration.bodies
    if handle.body not in bodies:
        bodies = bodies + (handle.body,)

    return HandleInvocation(
        Decision.accept(),
        Configuration(
            root=configuration.root,
            bodies=bodies,
            control=Evaluate(
                handle.body.expr,
                (receiver,) + arguments,
                handle.body.body_id,
            ),
            continuation=(ReturnBound(handle.result_bound),)
            + configuration.continuation,
            final_bound=configuration.final_bound,
        ),
    )
