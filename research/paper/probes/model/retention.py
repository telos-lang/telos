"""Abstract retention and reclamation model for paper P17.

This module intentionally models semantic ownership rather than Python object
lifetime. Retention roots own body identities, live-send dependencies, and
optionally historical worlds. Publication must satisfy every dependency owned by
every currently reachable root. Collection may reclaim only bodies/worlds that
are not reachable from the current world or any retained owner.

The model is conservative and single-threaded. It does not claim a production
GC algorithm or solve the acquire/reclaim race.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum

from .checker import ResearchDependency, validate_candidate
from .core import DispatchWorld
from .decisions import Decision
from .handles import ExactMethodHandle, FrozenFamilySnapshot
from .machine import Body, CodeRegistration, Configuration, check_body, check_world_link
from .projection import BindingMetadata, ProjectedWorld


class OwnerKind(Enum):
    PUBLIC_CODE = "public-code"
    EXACT_HANDLE = "exact-handle"
    FROZEN_FAMILY = "frozen-family"
    FRAME = "frame"
    CALLBACK = "callback"
    CONTINUATION = "continuation"
    PROXY = "proxy"


@dataclass(frozen=True)
class RetentionOwner:
    owner_id: str
    kind: OwnerKind
    body_ids: tuple[str, ...] = ()
    dependencies: tuple[ResearchDependency, ...] = ()
    world_ids: tuple[str, ...] = ()


@dataclass(frozen=True)
class RetentionState:
    current: ProjectedWorld
    bodies: tuple[Body, ...]
    owners: tuple[RetentionOwner, ...]
    retired_worlds: tuple[ProjectedWorld, ...] = ()


@dataclass(frozen=True)
class RetentionPublication:
    decision: Decision
    state: RetentionState


@dataclass(frozen=True)
class CollectionReport:
    state: RetentionState
    collected_body_ids: tuple[str, ...]
    collected_world_ids: tuple[str, ...]


def _dedup(values):
    result = []
    seen = set()
    for value in values:
        if value not in seen:
            seen.add(value)
            result.append(value)
    return tuple(result)


def active_dependencies(
    state: RetentionState,
) -> tuple[ResearchDependency, ...]:
    return _dedup(
        dependency
        for owner in state.owners
        for dependency in owner.dependencies
    )


def owner_body_ids(state: RetentionState) -> frozenset[str]:
    return frozenset(
        body_id
        for owner in state.owners
        for body_id in owner.body_ids
    )


def owner_world_ids(state: RetentionState) -> frozenset[str]:
    return frozenset(
        world_id
        for owner in state.owners
        for world_id in owner.world_ids
    )


def current_body_ids(state: RetentionState) -> frozenset[str]:
    return frozenset(
        row.binding.body_id
        for row in state.current.resolved.rows
    )


def reachable_body_ids(state: RetentionState) -> frozenset[str]:
    return current_body_ids(state) | owner_body_ids(state)


def reachable_world_ids(state: RetentionState) -> frozenset[str]:
    return frozenset((state.current.resolved.world_id,)) | owner_world_ids(state)


def add_owner(
    state: RetentionState,
    owner: RetentionOwner,
) -> RetentionState:
    if any(existing.owner_id == owner.owner_id for existing in state.owners):
        raise ValueError(f"duplicate retention owner {owner.owner_id!r}")
    return RetentionState(
        current=state.current,
        bodies=state.bodies,
        owners=state.owners + (owner,),
        retired_worlds=state.retired_worlds,
    )


def drop_owner(
    state: RetentionState,
    owner_id: str,
) -> RetentionState:
    if not any(owner.owner_id == owner_id for owner in state.owners):
        raise ValueError(f"unknown retention owner {owner_id!r}")
    return RetentionState(
        current=state.current,
        bodies=state.bodies,
        owners=tuple(
            owner for owner in state.owners if owner.owner_id != owner_id
        ),
        retired_worlds=state.retired_worlds,
    )


def owner_for_registration(
    registration: CodeRegistration,
) -> RetentionOwner:
    return RetentionOwner(
        owner_id=f"code:{registration.code_id}",
        kind=OwnerKind.PUBLIC_CODE,
        body_ids=registration.body_ids,
        dependencies=registration.dependencies,
        world_ids=(),
    )


def retention_from_configuration(
    configuration: Configuration,
) -> RetentionState:
    return RetentionState(
        current=configuration.root.current,
        bodies=configuration.bodies,
        owners=tuple(
            owner_for_registration(registration)
            for registration in configuration.root.registry
        ),
        retired_worlds=(),
    )


def owner_for_exact_handle(
    handle: ExactMethodHandle,
) -> RetentionOwner:
    """Root the frozen body and every live-send dependency it may execute."""

    return RetentionOwner(
        owner_id=f"exact:{handle.handle_id}",
        kind=OwnerKind.EXACT_HANDLE,
        body_ids=(handle.body.body_id,),
        dependencies=handle.body.dependencies,
        world_ids=(),
    )


def owner_for_frozen_family(
    snapshot: FrozenFamilySnapshot,
    bodies: tuple[Body, ...],
) -> RetentionOwner:
    body_ids = _dedup(
        row.binding.body_id
        for row in snapshot.acquired_world.resolved.rows
        if row.exact_call.selector == snapshot.selector
        and row.exact_call.generic == snapshot.generic
    )
    body_map = {body.body_id: body for body in bodies}
    missing = [body_id for body_id in body_ids if body_id not in body_map]
    if missing:
        raise ValueError(
            "frozen family references unavailable bodies: "
            + ", ".join(sorted(missing))
        )
    dependencies = _dedup(
        dependency
        for body_id in body_ids
        for dependency in body_map[body_id].dependencies
    )
    return RetentionOwner(
        owner_id=f"family:{snapshot.snapshot_id}",
        kind=OwnerKind.FROZEN_FAMILY,
        body_ids=body_ids,
        dependencies=dependencies,
        world_ids=(snapshot.acquired_world.resolved.world_id,),
    )


def publish_retained(
    state: RetentionState,
    candidate: DispatchWorld,
    metadata: tuple[BindingMetadata, ...],
    *,
    new_bodies: tuple[Body, ...] = (),
) -> RetentionPublication:
    """Validate one candidate against every currently retained obligation."""

    bodies = state.bodies + tuple(
        body for body in new_bodies if body not in state.bodies
    )
    for body in bodies:
        checked = check_body(candidate.graph, body)
        if not checked.accepted:
            return RetentionPublication(checked, state)

    validated = validate_candidate(
        candidate,
        metadata,
        active_dependencies(state),
        current=state.current,
        resolved_world_id=candidate.world_id,
    )
    if not validated.decision.accepted or validated.world is None:
        return RetentionPublication(validated.decision, state)

    linked = check_world_link(validated.world, bodies)
    if not linked.accepted:
        return RetentionPublication(linked, state)

    retired = state.retired_worlds
    if state.current.resolved.world_id != validated.world.resolved.world_id:
        retired = retired + (state.current,)

    return RetentionPublication(
        Decision.accept(),
        RetentionState(
            current=validated.world,
            bodies=bodies,
            owners=state.owners,
            retired_worlds=retired,
        ),
    )


def collect_unreachable(state: RetentionState) -> CollectionReport:
    """Reclaim only identities not reachable from current world or owners."""

    keep_bodies = reachable_body_ids(state)
    kept_bodies = tuple(
        body for body in state.bodies if body.body_id in keep_bodies
    )
    collected_bodies = tuple(
        body.body_id
        for body in state.bodies
        if body.body_id not in keep_bodies
    )

    keep_worlds = owner_world_ids(state)
    kept_retired = tuple(
        world
        for world in state.retired_worlds
        if world.resolved.world_id in keep_worlds
    )
    collected_worlds = tuple(
        world.resolved.world_id
        for world in state.retired_worlds
        if world.resolved.world_id not in keep_worlds
    )

    return CollectionReport(
        state=RetentionState(
            current=state.current,
            bodies=kept_bodies,
            owners=state.owners,
            retired_worlds=kept_retired,
        ),
        collected_body_ids=collected_bodies,
        collected_world_ids=collected_worlds,
    )
