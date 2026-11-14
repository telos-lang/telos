"""World-aware dispatch cache model for the bounded paper semantics.

A cache entry is valid only for one immutable semantic world and one structural
ExactCall. The model therefore keys by both world identity and the complete
ExactCall value represented by this research fragment.

This is not a production cache design. Evidence/access-context discriminators
that are outside ExactCall must be added before the model is extended to those
features.
"""

from __future__ import annotations

from dataclasses import dataclass

from .core import DispatchWorld, Selection
from .semantic import ExactCall, select_exact_call


@dataclass(frozen=True)
class CacheKey:
    world_id: str
    call: ExactCall


@dataclass(frozen=True)
class CacheStats:
    hits: int
    misses: int
    entries: int


class ResolutionCache:
    """Mutable cache over immutable worlds, with world-ID reuse detection."""

    def __init__(self) -> None:
        self._worlds: dict[str, DispatchWorld] = {}
        self._entries: dict[CacheKey, Selection] = {}
        self._hits = 0
        self._misses = 0

    def _bind_world_identity(self, world: DispatchWorld) -> None:
        existing = self._worlds.get(world.world_id)
        if existing is not None and existing != world:
            raise ValueError(
                f"world identity {world.world_id!r} reused for different semantics"
            )
        self._worlds[world.world_id] = world

    def resolve(self, world: DispatchWorld, call: ExactCall) -> Selection:
        self._bind_world_identity(world)
        key = CacheKey(world.world_id, call)
        cached = self._entries.get(key)
        if cached is not None:
            self._hits += 1
            return cached

        selected = select_exact_call(world, call)
        self._entries[key] = selected
        self._misses += 1
        return selected

    def clear(self) -> None:
        self._worlds.clear()
        self._entries.clear()
        self._hits = 0
        self._misses = 0

    def stats(self) -> CacheStats:
        return CacheStats(
            hits=self._hits,
            misses=self._misses,
            entries=len(self._entries),
        )


class UnversionedResolutionCache:
    """DELIBERATELY UNSOUND mutant: omits world identity from the key."""

    def __init__(self) -> None:
        self._entries: dict[ExactCall, Selection] = {}

    def resolve(self, world: DispatchWorld, call: ExactCall) -> Selection:
        cached = self._entries.get(call)
        if cached is not None:
            return cached
        selected = select_exact_call(world, call)
        self._entries[call] = selected
        return selected


def cache_matches_cold(
    cache: ResolutionCache,
    world: DispatchWorld,
    calls: tuple[ExactCall, ...],
) -> bool:
    """Compare cached lookup to a cold semantic selection for each call."""

    return all(
        cache.resolve(world, call) == select_exact_call(world, call)
        for call in calls
    )
