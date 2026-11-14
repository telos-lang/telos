"""Deterministic algorithmic scaling probe for the structural reference model.

This probe reports structural dimensions and explicit checker WorkBudget units.
It does NOT measure wall-clock time and does NOT represent Telos publication
latency. Projection remains global in the current incremental design, so its
exact-call cardinality is reported separately from selective dependency-check
budget consumption.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

import argparse
import json
import sys

from .checker import (
    collect_exact_calls,
    validate_candidate,
)
from .core import DispatchWorld, RouteEntry, RouteKey
from .decisions import WorkBudget
from .generators import generate_chain_case
from .incremental import (
    StructuralDependencyIndex,
    validate_candidate_incremental,
)


def _csv_ints(value: str) -> tuple[int, ...]:
    values = tuple(int(item) for item in value.split(",") if item)
    if not values or any(item < 0 for item in values):
        raise argparse.ArgumentTypeError(
            "expected a comma-separated list of nonnegative integers"
        )
    return values


def _decision(result) -> dict[str, object]:
    return {
        "kind": result.decision.kind.value,
        "reasons": list(result.decision.reasons),
    }


def _arms_total(world: DispatchWorld) -> int:
    return sum(len(entry.arms) for entry in world.entries)


def _unrelated_candidate(world: DispatchWorld) -> DispatchWorld:
    receiver = world.graph.runtime_types[-1]
    route = RouteKey(receiver, "unrelatedScalingSelector")
    if world.entry(route.receiver, route.selector) is not None:
        raise ValueError("scaling fixture already contains unrelated route")
    return DispatchWorld(
        graph=world.graph,
        entries=world.entries + (RouteEntry(route, ()),),
        generic_descriptors=world.generic_descriptors,
        world_id=world.world_id + "-unrelated",
    )


def _dense_order_candidate(world: DispatchWorld) -> DispatchWorld:
    return DispatchWorld(
        graph=world.graph,
        entries=tuple(
            RouteEntry(entry.key, tuple(reversed(entry.arms)))
            for entry in world.entries
        ),
        generic_descriptors=world.generic_descriptors,
        world_id=world.world_id + "-dense-order",
    )


def _measure_variant(
    current,
    candidate: DispatchWorld,
    metadata,
    dependencies,
    *,
    refusal_budget: int | None,
) -> dict[str, object]:
    changed = current.semantic.changed_route_keys(candidate)
    index = StructuralDependencyIndex.build(dependencies)
    affected = index.affected(changed)

    full_budget = WorkBudget()
    full = validate_candidate(
        candidate,
        metadata,
        dependencies,
        current=current,
        budget=full_budget,
    )

    incremental_budget = WorkBudget()
    incremental = validate_candidate_incremental(
        current,
        candidate,
        metadata,
        dependencies,
        budget=incremental_budget,
    )

    refusal = None
    if refusal_budget is not None:
        limited = WorkBudget(remaining=refusal_budget)
        limited_result = validate_candidate(
            candidate,
            metadata,
            dependencies,
            current=current,
            budget=limited,
        )
        refusal = {
            "limit": refusal_budget,
            "consumed": limited.consumed,
            "decision": _decision(limited_result),
        }

    return {
        "changed_route_keys": len(changed),
        "affected_dependency_indexes": len(affected),
        "projection_exact_calls": len(
            collect_exact_calls(dependencies)
        ),
        "full": {
            "decision": _decision(full),
            "checker_budget_units": full_budget.consumed,
        },
        "incremental": {
            "decision": _decision(incremental),
            "checker_budget_units": incremental_budget.consumed,
        },
        "verdicts_equal": (
            full.decision == incremental.decision
            and (
                not full.decision.accepted
                or full.world == incremental.world
            )
        ),
        "controlled_refusal": refusal,
    }


def measure_case(
    *,
    seed: int,
    receiver_depth: int,
    argument_depth: int,
    result_depth: int,
    arity: int,
    arm_count: int,
    refusal_budget: int | None = None,
) -> dict[str, object]:
    case = generate_chain_case(
        seed,
        receiver_depth=receiver_depth,
        argument_depth=argument_depth,
        result_depth=result_depth,
        arity=arity,
        arm_count=arm_count,
    )
    dependencies = (case.certificate,)

    baseline = validate_candidate(
        case.world,
        case.metadata,
        dependencies,
    )
    if not baseline.decision.accepted or baseline.world is None:
        return {
            "seed": seed,
            "status": "baseline-failed",
            "baseline": _decision(baseline),
        }

    domain = case.certificate.exact_domain
    common = {
        "seed": seed,
        "status": "measured",
        "receiver_depth": receiver_depth,
        "argument_depth": argument_depth,
        "result_depth": result_depth,
        "arity": arity,
        "arm_count": arm_count,
        "runtime_types": len(case.graph.runtime_types),
        "route_entries": len(case.world.entries),
        "arms_total": _arms_total(case.world),
        "call_domain_cells": len(domain),
        "dependencies": len(dependencies),
    }

    return {
        **common,
        "variants": {
            "zero-change": _measure_variant(
                baseline.world,
                case.world,
                case.metadata,
                dependencies,
                refusal_budget=refusal_budget,
            ),
            "unrelated-change": _measure_variant(
                baseline.world,
                _unrelated_candidate(case.world),
                case.metadata,
                dependencies,
                refusal_budget=refusal_budget,
            ),
            "dense-order-change": _measure_variant(
                baseline.world,
                _dense_order_candidate(case.world),
                case.metadata,
                dependencies,
                refusal_budget=refusal_budget,
            ),
        },
    }


def run_matrix(
    *,
    start_seed: int,
    receiver_depths: tuple[int, ...],
    argument_depths: tuple[int, ...],
    arities: tuple[int, ...],
    arm_counts: tuple[int, ...],
    refusal_budget: int | None,
) -> dict[str, object]:
    rows: list[dict[str, object]] = []
    seed = start_seed

    for receiver_depth in receiver_depths:
        if receiver_depth < 1:
            raise ValueError("receiver depth must be positive")
        for argument_depth in argument_depths:
            if argument_depth < 1:
                raise ValueError("argument depth must be positive")
            for arity in arities:
                for requested_arms in arm_counts:
                    maximum_arms = (
                        1 if arity == 0 else argument_depth
                    )
                    if requested_arms < 1 or requested_arms > maximum_arms:
                        continue
                    rows.append(
                        measure_case(
                            seed=seed,
                            receiver_depth=receiver_depth,
                            argument_depth=argument_depth,
                            result_depth=max(
                                argument_depth,
                                requested_arms,
                            ),
                            arity=arity,
                            arm_count=requested_arms,
                            refusal_budget=refusal_budget,
                        )
                    )
                    seed += 1

    mismatches = [
        {
            "seed": row["seed"],
            "variant": name,
        }
        for row in rows
        if row.get("status") == "measured"
        for name, variant in row["variants"].items()
        if not variant["verdicts_equal"]
    ]
    baseline_failures = [
        row for row in rows if row.get("status") != "measured"
    ]

    return {
        "artifact": "structural-scaling-v1",
        "status": "executed",
        "metric_scope": (
            "structural dimensions + checker WorkBudget units; "
            "no wall-clock timing"
        ),
        "projection_scope": (
            "projection remains global; projection_exact_calls is reported "
            "separately from selective dependency-check units"
        ),
        "rows": rows,
        "mismatches": mismatches,
        "baseline_failures": baseline_failures,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--start-seed", type=int, default=0)
    parser.add_argument(
        "--receiver-depths",
        type=_csv_ints,
        default=(1, 2, 4, 8),
    )
    parser.add_argument(
        "--argument-depths",
        type=_csv_ints,
        default=(1, 2, 4, 8),
    )
    parser.add_argument(
        "--arities",
        type=_csv_ints,
        default=(0, 1, 2),
    )
    parser.add_argument(
        "--arm-counts",
        type=_csv_ints,
        default=(1, 2, 4),
    )
    parser.add_argument(
        "--refusal-budget",
        type=int,
        default=None,
    )
    args = parser.parse_args(argv)
    if args.refusal_budget is not None and args.refusal_budget < 0:
        parser.error("--refusal-budget must be nonnegative")

    result = run_matrix(
        start_seed=args.start_seed,
        receiver_depths=args.receiver_depths,
        argument_depths=args.argument_depths,
        arities=args.arities,
        arm_counts=args.arm_counts,
        refusal_budget=args.refusal_budget,
    )
    print(json.dumps(result, sort_keys=True))
    return 0 if not result["mismatches"] and not result["baseline_failures"] else 1


if __name__ == "__main__":
    sys.exit(main())
