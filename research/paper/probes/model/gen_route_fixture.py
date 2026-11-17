"""Differential fixture for the Rust route checker (telos-semantic/src/routes.rs).

Generates nominal and union route sets over single-inheritance class trees,
decides them with the brute-force oracle in :mod:`regions`, and writes the
verdicts as JSON. The Rust test
``telos-semantic/tests/semantic/capabilities/route_oracle_differential.rs``
replays every case against ``form_declared_route_set`` and ``apply_route``.

Encoding of the Rust type world in the region model:

* every class, ``Any`` included, is one exact runtime tag;
* the nominal type ``C`` is the atom ``{t | t inherits from C}``;
* a union type is the union of its member atoms.

Regenerate with ``python3 -m model.gen_route_fixture`` from
``research/paper/probes``. Output is deterministic.
"""

from __future__ import annotations

import json
import random
from itertools import combinations, product
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Tuple

from . import regions as rg
from .regions import Arm, Universe, atom

FIXTURE_PATH = (
    Path(__file__).resolve().parents[4]
    / "telos-semantic"
    / "tests"
    / "fixtures"
    / "route_oracle_differential.json"
)

ROOT = "Any"

# name -> parent; ``Any`` is the implicit root of every tree.
HIERARCHIES: Dict[str, Dict[str, str]] = {
    "flat": {"A": ROOT, "B": ROOT, "C": ROOT},
    "tree": {"A": ROOT, "B": "A", "C": "A", "D": ROOT},
    "chain": {"A": ROOT, "B": "A", "C": "B", "D": ROOT},
    "forest": {"A": ROOT, "B": "A", "C": "A", "D": ROOT, "E": "D"},
}

SlotType = Tuple[str, ...]  # sorted union members; one member is a nominal


def ancestors(parents: Dict[str, str], name: str) -> List[str]:
    chain = [name]
    while name != ROOT:
        name = parents[name]
        chain.append(name)
    return chain


def universe_for(parents: Dict[str, str]) -> Universe:
    tags = (ROOT, *sorted(parents))
    atoms = {
        cls: frozenset(tag for tag in tags if cls in ancestors(parents, tag))
        for cls in tags
    }
    return Universe(tags, atoms)


def region_of(slot: SlotType) -> rg.Region:
    region = atom(slot[0])
    for member in slot[1:]:
        region = rg.union(region, atom(member))
    return region


def slot_types(parents: Dict[str, str]) -> List[SlotType]:
    classes = [ROOT, *sorted(parents)]
    nominals = [(cls,) for cls in classes]
    unions = [pair for pair in combinations(sorted(parents), 2)]
    return nominals + unions


def make_arms(domains: Sequence[Sequence[SlotType]], results: Sequence[str]) -> List[Arm]:
    return [
        Arm(index, tuple(region_of(slot) for slot in domain), atom(result))
        for index, (domain, result) in enumerate(zip(domains, results))
    ]


def call_record(universe: Universe, arms: Sequence[Arm], call: Sequence[SlotType]) -> dict:
    dens = [sorted(universe.den(region_of(slot))) for slot in call]
    selected: List[Optional[int]] = [
        rg.oracle_select(universe, arms, tags) for tags in product(*dens)
    ]
    covered = all(choice is not None for choice in selected)
    record = {
        "args": [list(slot) for slot in call],
        "covered": covered,
        "selected": sorted({choice for choice in selected if choice is not None}),
    }
    if all(len(slot) == 1 for slot in call):
        record["exact"] = rg.oracle_select(universe, arms, [slot[0] for slot in call])
    return record


def case_record(
    name: str,
    hierarchy: str,
    domains: Sequence[Sequence[SlotType]],
    results: Sequence[str],
    rng: random.Random,
) -> dict:
    parents = HIERARCHIES[hierarchy]
    universe = universe_for(parents)
    arms = make_arms(domains, results)
    verdict = rg.oracle_coherent(universe, arms)
    record = {
        "name": name,
        "hierarchy": hierarchy,
        "arms": [
            {"domain": [list(slot) for slot in domain], "result": result}
            for domain, result in zip(domains, results)
        ],
        "oracle_coherent": verdict.coherent,
        "oracle_reason": verdict.reason,
        "rule_admitted": rg.admitted(universe, arms),
        "calls": [],
    }
    if verdict.coherent:
        types = slot_types(parents)
        slots = len(domains[0])
        every = list(product(types, repeat=slots))
        calls = every if len(every) <= 16 else rng.sample(every, 16)
        record["calls"] = [call_record(universe, arms, call) for call in calls]
    return record


def generate() -> dict:
    rng = random.Random(0x7E105)
    cases: List[dict] = []
    for hierarchy, parents in HIERARCHIES.items():
        types = slot_types(parents)
        classes = [ROOT, *sorted(parents)]

        # One slot, two arms, uniform result: exhaustive.
        for index, (left, right) in enumerate(combinations(types, 2)):
            cases.append(
                case_record(f"{hierarchy}/1x2/{index}", hierarchy, [[left], [right]], [ROOT, ROOT], rng)
            )

        # One slot, three or four arms, random results.
        for index in range(60):
            count = rng.choice([3, 3, 4])
            domains = [[slot] for slot in rng.sample(types, count)]
            uniform = rng.random() < 0.5
            results = [ROOT if uniform else rng.choice(classes) for _ in domains]
            cases.append(case_record(f"{hierarchy}/1xN/{index}", hierarchy, domains, results, rng))

        # Two slots, two to four arms, random results.
        packs = list(product(types, repeat=2))
        for index in range(80):
            count = rng.choice([2, 3, 3, 4])
            domains = [list(pack) for pack in rng.sample(packs, count)]
            uniform = rng.random() < 0.6
            results = [ROOT if uniform else rng.choice(classes) for _ in domains]
            cases.append(case_record(f"{hierarchy}/2xN/{index}", hierarchy, domains, results, rng))

    return {
        "generator": "research/paper/probes/model/gen_route_fixture.py",
        "root": ROOT,
        "hierarchies": HIERARCHIES,
        "cases": cases,
    }


def render() -> str:
    """One case per line: compact, and diffs stay per-case."""

    data = generate()
    cases = data.pop("cases")
    head = json.dumps(data, sort_keys=True)
    lines = ",\n".join(json.dumps(case, sort_keys=True, separators=(",", ":")) for case in cases)
    return head[:-1] + ', "cases": [\n' + lines + "\n]}\n"


def main() -> None:
    FIXTURE_PATH.parent.mkdir(parents=True, exist_ok=True)
    FIXTURE_PATH.write_text(render())
    data = generate()
    coherent = sum(1 for case in data["cases"] if case["oracle_coherent"])
    print(f"wrote {FIXTURE_PATH}: {len(data['cases'])} cases, {coherent} coherent")


if __name__ == "__main__":
    main()
