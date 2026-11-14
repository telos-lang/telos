"""Generate P10 abstract histories from structural-model compatibility results.

The output schema is consumed by runtime/linearizability.py. Compatibility sets
are derived by running the Python structural candidate checker over concrete
Call/Direct dependencies; they are not hand-written labels.

This remains research-artifact correspondence, not Telos concurrency evidence.
Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

import argparse
import json
import sys

from .checker import DirectDependency, validate_candidate
from .scenarios import build_paper_scenario
from .semantic import ExactCall


SCENARIOS = (
    "overlap-stale-publish",
    "publish-then-register-reject",
    "overlap-capture-old",
    "overlap-capture-new",
    "broken-latest-capture",
)


def _oracle():
    scenario = build_paper_scenario()
    current = scenario.initial_configuration.root.current
    old = scenario.old_caller.dependencies[0]
    call = ExactCall("Dog", "describe", (), None)
    binding = current.resolved.resolve_exact(call)
    if binding is None:
        raise ValueError("canonical W0 lacks Dog describe binding")

    direct = DirectDependency(
        cert_id="old-direct-dog-describe",
        exact_call=call,
        binding_id=binding.binding_id,
        body_id=binding.body_id,
        body_digest=binding.body_digest,
    )
    obligations = {
        "old-call": old,
        "old-direct": direct,
    }

    world_inputs = {
        "W0": (
            current.semantic,
            (
                # W0 resolves both Animal and Dog through the old binding.
                scenario.safe_metadata[0],
            ),
        ),
        "W1": (
            scenario.safe_candidate,
            scenario.safe_metadata,
        ),
    }

    worlds = {}
    for world_id, (world, metadata) in world_inputs.items():
        satisfies = []
        for name, dependency in obligations.items():
            result = validate_candidate(
                world,
                metadata,
                (dependency,),
                current=current,
                resolved_world_id=world_id,
            )
            if result.decision.accepted:
                satisfies.append(name)
        worlds[world_id] = {
            "valid": world.well_formed(),
            "satisfies": satisfies,
        }

    if set(worlds["W0"]["satisfies"]) != set(obligations):
        raise ValueError("canonical W0 does not satisfy expected obligations")
    if set(worlds["W1"]["satisfies"]) != {"old-call"}:
        raise ValueError("canonical W1 compatibility partition changed")

    return worlds


def _base():
    return {
        "schema": 1,
        "complete": True,
        "initial_world": "W0",
        "initial_generation": 0,
        "initial_dependencies": ["old-call"],
        "worlds": _oracle(),
    }


def history_document(name: str) -> dict[str, object]:
    if name not in SCENARIOS:
        raise ValueError(f"unknown history scenario {name!r}")

    document = _base()

    if name == "overlap-stale-publish":
        document["operations"] = [
            {
                "id": "publish-W1-at-g0",
                "kind": "publish",
                "start": 0,
                "end": 5,
                "world": "W1",
                "expected_generation": 0,
                "observed": {
                    "status": "stale",
                    "generation": 1,
                },
            },
            {
                "id": "register-old-direct",
                "kind": "register",
                "start": 1,
                "end": 3,
                "add_dependencies": ["old-direct"],
                "observed": {
                    "status": "accepted",
                    "generation": 1,
                },
            },
        ]
        document["expected_oracle_status"] = "linearizable"
        return document

    if name == "publish-then-register-reject":
        document["operations"] = [
            {
                "id": "publish-W1",
                "kind": "publish",
                "start": 0,
                "end": 1,
                "world": "W1",
                "observed": {
                    "status": "accepted",
                    "generation": 1,
                },
            },
            {
                "id": "register-old-direct",
                "kind": "register",
                "start": 2,
                "end": 3,
                "add_dependencies": ["old-direct"],
                "observed": {
                    "status": "rejected",
                    "generation": 1,
                },
            },
        ]
        document["expected_oracle_status"] = "linearizable"
        return document

    if name in {"overlap-capture-old", "overlap-capture-new"}:
        observed_world = (
            "W0" if name == "overlap-capture-old" else "W1"
        )
        observed_generation = 0 if observed_world == "W0" else 1
        document["operations"] = [
            {
                "id": "publish-W1",
                "kind": "publish",
                "start": 0,
                "end": 4,
                "world": "W1",
                "observed": {
                    "status": "accepted",
                    "generation": 1,
                },
            },
            {
                "id": "capture-overlap",
                "kind": "capture",
                "start": 1,
                "end": 3,
                "observed": {
                    "world": observed_world,
                    "generation": observed_generation,
                },
            },
        ]
        document["expected_oracle_status"] = "linearizable"
        return document

    document["operations"] = [
        {
            "id": "publish-W1",
            "kind": "publish",
            "start": 0,
            "end": 1,
            "world": "W1",
            "observed": {
                "status": "accepted",
                "generation": 1,
            },
        },
        {
            "id": "capture-after",
            "kind": "capture",
            "start": 2,
            "end": 3,
            "observed": {
                "world": "W0",
                "generation": 0,
            },
        },
    ]
    document["expected_oracle_status"] = "nonlinearizable"
    return document


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scenario", choices=SCENARIOS)
    args = parser.parse_args(argv)
    print(json.dumps(history_document(args.scenario), sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
