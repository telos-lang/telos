"""Set-theoretic region route oracle.

Reference model for docs/formal/typed-dispatch-core.md and the Coq file
formal/RegionRouteCore.v. Two deliberately independent layers:

* the *rule* layer mirrors the admission rules (MEET, DISTINCT, MONOTONE) and
  the least-arm selector exactly as the calculus states them, componentwise;
* the *oracle* layer ignores the rules and decides coherence by brute force
  over explicit sets of runtime tuples.

Tests compare the two. Neither layer is the Telos compiler or runtime.
"""

from __future__ import annotations

from dataclasses import dataclass
from itertools import product
from typing import Callable, FrozenSet, Iterable, Mapping, Optional, Sequence, Tuple

Tag = str
Region = tuple  # ("top",) | ("bot",) | ("atom", name) | ("union", l, r) | ("inter", l, r) | ("compl", r)

TOP: Region = ("top",)
BOT: Region = ("bot",)


def atom(name: str) -> Region:
    return ("atom", name)


def union(left: Region, right: Region) -> Region:
    return ("union", left, right)


def inter(left: Region, right: Region) -> Region:
    return ("inter", left, right)


def compl(inner: Region) -> Region:
    return ("compl", inner)


@dataclass(frozen=True)
class Universe:
    """Finite exact-tag universe plus the atom oracle."""

    tags: Tuple[Tag, ...]
    atoms: Mapping[str, FrozenSet[Tag]]

    def member(self, region: Region, tag: Tag) -> bool:
        kind = region[0]
        if kind == "top":
            return True
        if kind == "bot":
            return False
        if kind == "atom":
            return tag in self.atoms[region[1]]
        if kind == "union":
            return self.member(region[1], tag) or self.member(region[2], tag)
        if kind == "inter":
            return self.member(region[1], tag) and self.member(region[2], tag)
        if kind == "compl":
            return not self.member(region[1], tag)
        raise ValueError(f"unknown region form {kind!r}")

    def den(self, region: Region) -> FrozenSet[Tag]:
        return frozenset(tag for tag in self.tags if self.member(region, tag))

    def sub(self, left: Region, right: Region) -> bool:
        return all(self.member(right, tag) for tag in self.tags if self.member(left, tag))

    def empty(self, region: Region) -> bool:
        return not any(self.member(region, tag) for tag in self.tags)


@dataclass(frozen=True)
class Arm:
    arm_id: int
    domain: Tuple[Region, ...]
    result: Region


# ---------------------------------------------------------------- rule layer


def admits(universe: Universe, arm: Arm, tags: Sequence[Tag]) -> bool:
    return len(arm.domain) == len(tags) and all(
        universe.member(region, tag) for region, tag in zip(arm.domain, tags)
    )


def pack_sub(universe: Universe, left: Sequence[Region], right: Sequence[Region]) -> bool:
    return len(left) == len(right) and all(universe.sub(a, b) for a, b in zip(left, right))


def arm_le(universe: Universe, left: Arm, right: Arm) -> bool:
    return pack_sub(universe, left.domain, right.domain)


def pack_inter(left: Sequence[Region], right: Sequence[Region]) -> Tuple[Region, ...]:
    return tuple(inter(a, b) for a, b in zip(left, right))


def overlap(universe: Universe, left: Arm, right: Arm) -> bool:
    return all(not universe.empty(region) for region in pack_inter(left.domain, right.domain))


def is_meet(universe: Universe, meet: Arm, left: Arm, right: Arm) -> bool:
    return (
        arm_le(universe, meet, left)
        and arm_le(universe, meet, right)
        and pack_sub(universe, pack_inter(left.domain, right.domain), meet.domain)
    )


def meet_ok(universe: Universe, arms: Sequence[Arm], left: Arm, right: Arm) -> bool:
    return not overlap(universe, left, right) or any(
        is_meet(universe, candidate, left, right) for candidate in arms
    )


def distinct_ok(universe: Universe, left: Arm, right: Arm) -> bool:
    return not (arm_le(universe, left, right) and arm_le(universe, right, left)) or (
        left.arm_id == right.arm_id
    )


def monotone_ok(universe: Universe, left: Arm, right: Arm) -> bool:
    return not arm_le(universe, left, right) or universe.sub(left.result, right.result)


Rule = Callable[[Universe, Sequence[Arm], Arm, Arm], bool]

RULES: Mapping[str, Rule] = {
    "meet": meet_ok,
    "distinct": lambda universe, arms, left, right: distinct_ok(universe, left, right),
    "monotone": lambda universe, arms, left, right: monotone_ok(universe, left, right),
}


def admitted(universe: Universe, arms: Sequence[Arm], skip: Iterable[str] = ()) -> bool:
    """Admission under all rules except those named in ``skip`` (mutant hook)."""

    active = [rule for name, rule in RULES.items() if name not in set(skip)]
    return all(rule(universe, arms, a, b) for a in arms for b in arms for rule in active)


def select(universe: Universe, arms: Sequence[Arm], tags: Sequence[Tag]) -> Optional[Arm]:
    for arm in arms:
        if admits(universe, arm, tags) and all(
            arm_le(universe, arm, other) for other in arms if admits(universe, other, tags)
        ):
            return arm
    return None


def call_check(
    universe: Universe, arms: Sequence[Arm], call: Sequence[Region], result: Region
) -> bool:
    slots = [sorted(universe.den(region)) for region in call]
    for tags in product(*slots):
        chosen = select(universe, arms, tags)
        if chosen is None or not universe.sub(chosen.result, result):
            return False
    return True


# -------------------------------------------------------------- oracle layer


def domain_tuples(universe: Universe, arm: Arm) -> FrozenSet[Tuple[Tag, ...]]:
    return frozenset(product(*[sorted(universe.den(region)) for region in arm.domain]))


@dataclass(frozen=True)
class OracleVerdict:
    coherent: bool
    reason: str = ""
    witness: Tuple[Tag, ...] = ()


def oracle_coherent(universe: Universe, arms: Sequence[Arm]) -> OracleVerdict:
    """Brute-force coherence over explicit tuple sets.

    For every runtime tuple some arm admits, exactly one declaration identity
    must have a tuple set contained in every other admitting arm's tuple set,
    and its result denotation must lie inside every admitting arm's result.
    """

    extents = {index: domain_tuples(universe, arm) for index, arm in enumerate(arms)}
    for tags in sorted(set().union(*extents.values()) if extents else ()):
        admitting = [index for index in extents if tags in extents[index]]
        least = [
            index
            for index in admitting
            if all(extents[index] <= extents[other] for other in admitting)
        ]
        identities = {arms[index].arm_id for index in least}
        if not least:
            return OracleVerdict(False, "ambiguous", tags)
        if len(identities) != 1:
            return OracleVerdict(False, "duplicate", tags)
        chosen = arms[least[0]]
        for other in admitting:
            if not universe.den(chosen.result) <= universe.den(arms[other].result):
                return OracleVerdict(False, "widening", tags)
    return OracleVerdict(True)


def oracle_select(
    universe: Universe, arms: Sequence[Arm], tags: Sequence[Tag]
) -> Optional[int]:
    """Declaration identity of the unique least admitting arm, if any."""

    key = tuple(tags)
    extents = [domain_tuples(universe, arm) for arm in arms]
    admitting = [index for index, extent in enumerate(extents) if key in extent]
    least = {
        arms[index].arm_id
        for index in admitting
        if all(extents[index] <= extents[other] for other in admitting)
    }
    return next(iter(least)) if len(least) == 1 else None
