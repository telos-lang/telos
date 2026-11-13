"""Bounded exhaustive selector comparison. Prints one JSON summary line."""

from __future__ import annotations

import argparse
from itertools import combinations
import json
import sys

from .core import Arm, DispatchKey, DispatchWorld, RouteEntry, RouteKey, SelectionKind
from .core import select_minima, select_reference
from .fixtures import demo_graph


def enumerate_worlds(max_arms: int) -> dict[str, int | str]:
    graph = demo_graph()
    possible = tuple(
        Arm(f"p-{parameter}-r-{result}", (parameter,), result, "b", "h")
        for parameter in ("Animal", "Dog", "Cat")
        for result in ("Text", "HtmlText", "Socket")
    )
    checked = invalid = disagreements = 0
    keys = tuple(
        DispatchKey("Animal", "format", (argument,), None)
        for argument in graph.runtime_types
    )
    for count in range(min(max_arms, len(possible)) + 1):
        for arms in combinations(possible, count):
            world = DispatchWorld(
                graph, (RouteEntry(RouteKey("Animal", "format"), arms),)
            )
            checked += 1
            invalid += not world.well_formed()
            for key in keys:
                if select_reference(world, key) != select_minima(world, key):
                    disagreements += 1
    return {
        "artifact": "finite-selector-enumerator-v1",
        "status": "executed",
        "type_graph": "demo_graph",
        "runtime_types": len(graph.runtime_types),
        "possible_unary_arms": len(possible),
        "max_arms": max_arms,
        "worlds_checked": checked,
        "invalid_worlds": invalid,
        "selector_cases_compared": checked * len(keys),
        "oracle_algorithm_disagreements": disagreements,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--max-arms", type=int, default=3, choices=range(0, 10))
    args = parser.parse_args(argv)
    result = enumerate_worlds(args.max_arms)
    print(json.dumps(result, sort_keys=True))
    return 0 if result["oracle_algorithm_disagreements"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
