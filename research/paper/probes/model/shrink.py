"""Greedy counterexample shrinking for immutable model vectors.

The shrinker never decides what constitutes a failure. Callers supply an
`interesting` predicate, normally "the differential mismatch still occurs".
Candidates are tried deterministically and accepted only when that predicate
remains true.
"""

from __future__ import annotations

from dataclasses import replace
from typing import Callable

from .codec import ModelVector
from .core import DispatchWorld, RouteEntry


Interesting = Callable[[ModelVector], bool]


def _without_tuple_item(values: tuple, index: int) -> tuple:
    return values[:index] + values[index + 1 :]


def _candidate_vectors(vector: ModelVector):
    # Drop dependencies first: the smallest counterexample usually carries
    # only the assumption necessary to expose the semantic mismatch.
    for index in range(len(vector.dependencies)):
        yield replace(
            vector,
            dependencies=_without_tuple_item(vector.dependencies, index),
        )

    # Drop unneeded binding metadata.
    for index in range(len(vector.metadata)):
        yield replace(
            vector,
            metadata=_without_tuple_item(vector.metadata, index),
        )

    # Drop complete receiver/selector route entries.
    for index in range(len(vector.world.entries)):
        candidate_world = DispatchWorld(
            graph=vector.world.graph,
            entries=_without_tuple_item(vector.world.entries, index),
            generic_descriptors=vector.world.generic_descriptors,
            world_id=vector.world.world_id,
        )
        yield replace(vector, world=candidate_world)

    # Then minimize arms inside each surviving route entry.
    for entry_index, entry in enumerate(vector.world.entries):
        for arm_index in range(len(entry.arms)):
            candidate_entry = RouteEntry(
                entry.key,
                _without_tuple_item(entry.arms, arm_index),
            )
            entries = list(vector.world.entries)
            entries[entry_index] = candidate_entry
            candidate_world = DispatchWorld(
                graph=vector.world.graph,
                entries=tuple(entries),
                generic_descriptors=vector.world.generic_descriptors,
                world_id=vector.world.world_id,
            )
            yield replace(vector, world=candidate_world)


def greedy_shrink(
    vector: ModelVector,
    interesting: Interesting,
    *,
    max_passes: int = 100,
) -> ModelVector:
    """Return a deterministic locally minimal vector.

    The function assumes the input is already interesting. It does not catch
    exceptions from the predicate; a local harness should classify those
    separately from a semantic counterexample.
    """

    if max_passes < 0:
        raise ValueError("max_passes must be nonnegative")
    if not interesting(vector):
        raise ValueError("initial vector is not interesting")

    current = vector
    passes = 0
    while passes < max_passes:
        passes += 1
        improved = False
        for candidate in _candidate_vectors(current):
            if interesting(candidate):
                current = candidate
                improved = True
                break
        if not improved:
            break
    return current
