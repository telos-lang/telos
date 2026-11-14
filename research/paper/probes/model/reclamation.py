"""Bounded capture/reclamation race model for paper P17.

The ownership model in retention.py answers which worlds/bodies are semantically
reachable. This module models a narrower concurrency question: how a send can
safely acquire a lease on the current immutable world while a publisher retires
and a reclaimer considers the previous world.

The correct protocol is modeled as:

1. reader publishes a hazard for the observed current world;
2. reclaimer never frees a retired world with a hazard or live lease;
3. reader converts its hazard into a counted lease; and
4. release drops that lease, after which reclamation may proceed.

A deliberately broken reclaimer can ignore hazards. The bounded interleaving
enumerator is expected to expose protect(W0) -> publish(W1) -> reclaim(W0) ->
pin(W0) as a use-after-reclaim control.

This is an abstract sequentially consistent state machine, not a proof of a
specific atomics/memory-order implementation.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

from dataclasses import dataclass, replace
from itertools import combinations


@dataclass(frozen=True)
class WorldLifetime:
    world_id: str
    retired: bool = False
    leases: int = 0
    reclaimed: bool = False


@dataclass(frozen=True)
class ReaderLifetime:
    reader_id: str
    hazard_world: str | None = None
    lease_world: str | None = None


@dataclass(frozen=True)
class LifetimeState:
    current_world: str
    worlds: tuple[WorldLifetime, ...]
    readers: tuple[ReaderLifetime, ...]


@dataclass(frozen=True)
class RaceOutcome:
    schedule: tuple[str, ...]
    violation: str | None
    final_state: LifetimeState


class LifetimeViolation(RuntimeError):
    pass


def initial_lifetime_state(
    *,
    world_id: str = "W0",
    readers: tuple[str, ...] = ("reader",),
) -> LifetimeState:
    return LifetimeState(
        current_world=world_id,
        worlds=(WorldLifetime(world_id),),
        readers=tuple(
            ReaderLifetime(reader_id)
            for reader_id in readers
        ),
    )


def _world_map(state: LifetimeState) -> dict[str, WorldLifetime]:
    return {world.world_id: world for world in state.worlds}


def _reader_map(state: LifetimeState) -> dict[str, ReaderLifetime]:
    return {reader.reader_id: reader for reader in state.readers}


def _replace_world(
    state: LifetimeState,
    updated: WorldLifetime,
) -> LifetimeState:
    return replace(
        state,
        worlds=tuple(
            updated if world.world_id == updated.world_id else world
            for world in state.worlds
        ),
    )


def _replace_reader(
    state: LifetimeState,
    updated: ReaderLifetime,
) -> LifetimeState:
    return replace(
        state,
        readers=tuple(
            updated if reader.reader_id == updated.reader_id else reader
            for reader in state.readers
        ),
    )


def protect_current(
    state: LifetimeState,
    reader_id: str,
) -> LifetimeState:
    reader = _reader_map(state).get(reader_id)
    if reader is None:
        raise LifetimeViolation("unknown reader")
    if reader.hazard_world is not None or reader.lease_world is not None:
        raise LifetimeViolation("reader already owns capture state")

    current = _world_map(state).get(state.current_world)
    if current is None or current.reclaimed:
        raise LifetimeViolation("current world is unavailable")

    return _replace_reader(
        state,
        replace(reader, hazard_world=state.current_world),
    )


def pin_hazard(
    state: LifetimeState,
    reader_id: str,
) -> LifetimeState:
    reader = _reader_map(state).get(reader_id)
    if reader is None or reader.hazard_world is None:
        raise LifetimeViolation("reader has no protected world")
    world = _world_map(state).get(reader.hazard_world)
    if world is None or world.reclaimed:
        raise LifetimeViolation(
            "USE_AFTER_RECLAIM: protected world was reclaimed before pin"
        )

    state = _replace_world(
        state,
        replace(world, leases=world.leases + 1),
    )
    reader = _reader_map(state)[reader_id]
    return _replace_reader(
        state,
        replace(
            reader,
            hazard_world=None,
            lease_world=world.world_id,
        ),
    )


def release_lease(
    state: LifetimeState,
    reader_id: str,
) -> LifetimeState:
    reader = _reader_map(state).get(reader_id)
    if reader is None or reader.lease_world is None:
        raise LifetimeViolation("reader has no live lease")
    world = _world_map(state).get(reader.lease_world)
    if world is None or world.reclaimed or world.leases <= 0:
        raise LifetimeViolation("lease references unavailable world")

    state = _replace_world(
        state,
        replace(world, leases=world.leases - 1),
    )
    reader = _reader_map(state)[reader_id]
    return _replace_reader(
        state,
        replace(reader, lease_world=None),
    )


def publish_world(
    state: LifetimeState,
    new_world_id: str,
) -> LifetimeState:
    worlds = _world_map(state)
    if new_world_id in worlds:
        raise LifetimeViolation("world identity reused")

    old = worlds.get(state.current_world)
    if old is None or old.reclaimed:
        raise LifetimeViolation("current world unavailable at publish")

    retired_old = replace(old, retired=True)
    updated_worlds = tuple(
        retired_old if world.world_id == old.world_id else world
        for world in state.worlds
    ) + (WorldLifetime(new_world_id),)

    return LifetimeState(
        current_world=new_world_id,
        worlds=updated_worlds,
        readers=state.readers,
    )


def reclaim_retired(
    state: LifetimeState,
    *,
    ignore_hazards: bool = False,
) -> LifetimeState:
    hazards = {
        reader.hazard_world
        for reader in state.readers
        if reader.hazard_world is not None
    }
    updated = []
    for world in state.worlds:
        if (
            world.retired
            and not world.reclaimed
            and world.leases == 0
            and (ignore_hazards or world.world_id not in hazards)
        ):
            updated.append(replace(world, reclaimed=True))
        else:
            updated.append(world)
    return replace(state, worlds=tuple(updated))


def interleavings(
    left: tuple[str, ...],
    right: tuple[str, ...],
) -> tuple[tuple[str, ...], ...]:
    """All merges preserving order inside each operation sequence."""

    total = len(left) + len(right)
    schedules = []
    for left_positions in combinations(range(total), len(left)):
        positions = set(left_positions)
        left_index = 0
        right_index = 0
        schedule = []
        for index in range(total):
            if index in positions:
                schedule.append(left[left_index])
                left_index += 1
            else:
                schedule.append(right[right_index])
                right_index += 1
        schedules.append(tuple(schedule))
    return tuple(schedules)


def explore_capture_reclaim_race(
    *,
    ignore_hazards: bool = False,
) -> tuple[RaceOutcome, ...]:
    schedules = interleavings(
        ("protect", "pin"),
        ("publish", "reclaim"),
    )
    outcomes = []

    for schedule in schedules:
        state = initial_lifetime_state()
        violation = None
        for operation in schedule:
            try:
                if operation == "protect":
                    state = protect_current(state, "reader")
                elif operation == "pin":
                    state = pin_hazard(state, "reader")
                elif operation == "publish":
                    state = publish_world(state, "W1")
                elif operation == "reclaim":
                    state = reclaim_retired(
                        state,
                        ignore_hazards=ignore_hazards,
                    )
                else:
                    raise AssertionError(operation)
            except LifetimeViolation as error:
                violation = str(error)
                break
        outcomes.append(
            RaceOutcome(
                schedule=schedule,
                violation=violation,
                final_state=state,
            )
        )

    return tuple(outcomes)
