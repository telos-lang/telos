"""Deterministic structural full-vs-incremental differential sweep.

This is a model probe, not a benchmark and not Telos execution. It constructs
small valid worlds, derives several semantically meaningful candidate edits,
and compares full validation with the changed-key incremental validator.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

import argparse
from dataclasses import replace
import json
import sys

from .checker import (
    AbsentDependency,
    DirectDependency,
    ResearchDependency,
    validate_candidate,
)
from .codec import ModelVector, to_document
from .core import DispatchWorld, RouteEntry, RouteKey
from .generators import GeneratedCase, generate_chain_case
from .incremental import validate_candidate_incremental
from .projection import BindingMetadata, ProjectedWorld
from .semantic import ExactCall


def _decision_record(result):
    return {
        "kind": result.decision.kind.value,
        "reasons": list(result.decision.reasons),
    }


def _equivalent(full, incremental) -> bool:
    if full.decision != incremental.decision:
        return False
    if full.decision.accepted:
        return full.world == incremental.world
    return True


def _reordered_world(case: GeneratedCase) -> DispatchWorld:
    return DispatchWorld(
        graph=case.world.graph,
        entries=tuple(
            RouteEntry(entry.key, tuple(reversed(entry.arms)))
            for entry in case.world.entries
        ),
        generic_descriptors=case.world.generic_descriptors,
        world_id=case.world.world_id + "-reordered",
    )


def _missing_receiver_world(case: GeneratedCase) -> DispatchWorld:
    receiver = case.certificate.exact_domain[-1].receiver
    return DispatchWorld(
        graph=case.world.graph,
        entries=tuple(
            entry
            for entry in case.world.entries
            if entry.key != RouteKey(receiver, case.certificate.selector)
        ),
        generic_descriptors=case.world.generic_descriptors,
        world_id=case.world.world_id + "-missing",
    )


def _metadata_digest_change(
    metadata: tuple[BindingMetadata, ...],
    binding_id: str,
) -> tuple[BindingMetadata, ...]:
    return tuple(
        replace(
            item,
            body_digest=item.body_digest + "-changed",
        )
        if item.binding_id == binding_id
        else item
        for item in metadata
    )


def _direct_for_call(
    current: ProjectedWorld,
    call: ExactCall,
) -> DirectDependency:
    binding = current.resolved.resolve_exact(call)
    if binding is None:
        raise ValueError("generated baseline lacks direct target")
    return DirectDependency(
        cert_id="generated-direct",
        exact_call=call,
        binding_id=binding.binding_id,
        body_id=binding.body_id,
        body_digest=binding.body_digest,
        inline_digest=binding.inline_digest,
    )


def _absence_insertion(
    case: GeneratedCase,
) -> tuple[DispatchWorld, AbsentDependency]:
    receiver = case.certificate.exact_domain[0].receiver
    route = RouteKey(receiver, "newSelector")
    candidate = DispatchWorld(
        graph=case.world.graph,
        entries=case.world.entries + (RouteEntry(route, ()),),
        generic_descriptors=case.world.generic_descriptors,
        world_id=case.world.world_id + "-negative-insertion",
    )
    return (
        candidate,
        AbsentDependency(
            cert_id="generated-absent",
            route=route,
        ),
    )


def _variants(
    case: GeneratedCase,
    current: ProjectedWorld,
) -> tuple[
    tuple[
        str,
        DispatchWorld,
        tuple[BindingMetadata, ...],
        tuple[ResearchDependency, ...],
    ],
    ...,
]:
    call_dependencies: tuple[ResearchDependency, ...] = (case.certificate,)
    exact_call = case.certificate.exact_domain[-1]
    direct = _direct_for_call(current, exact_call)
    binding = current.resolved.resolve_exact(exact_call)
    if binding is None:
        raise ValueError("generated baseline lacks selected binding")
    changed_metadata = _metadata_digest_change(
        case.metadata,
        binding.binding_id,
    )
    absence_candidate, absent = _absence_insertion(case)

    return (
        (
            "unchanged",
            case.world,
            case.metadata,
            call_dependencies,
        ),
        (
            "declaration-order",
            _reordered_world(case),
            case.metadata,
            call_dependencies,
        ),
        (
            "missing-coverage",
            _missing_receiver_world(case),
            case.metadata,
            call_dependencies,
        ),
        (
            "indirect-body-metadata-change",
            case.world,
            changed_metadata,
            call_dependencies,
        ),
        (
            "direct-body-metadata-change",
            case.world,
            changed_metadata,
            call_dependencies + (direct,),
        ),
        (
            "negative-lookup-insertion",
            absence_candidate,
            case.metadata,
            call_dependencies + (absent,),
        ),
    )


def run_sweep(
    *,
    start_seed: int = 0,
    cases: int = 32,
    arity: int = 1,
) -> dict[str, object]:
    if cases < 0:
        raise ValueError("cases must be nonnegative")
    if arity < 0:
        raise ValueError("arity must be nonnegative")

    compared = 0
    mismatches: list[dict[str, object]] = []
    baseline_failures: list[dict[str, object]] = []

    for seed in range(start_seed, start_seed + cases):
        case = generate_chain_case(seed, arity=arity)
        baseline = validate_candidate(
            case.world,
            case.metadata,
            (case.certificate,),
        )
        if not baseline.decision.accepted or baseline.world is None:
            baseline_failures.append(
                {
                    "seed": seed,
                    "decision": _decision_record(baseline),
                    "vector": to_document(
                        ModelVector(
                            case.world,
                            case.metadata,
                            (case.certificate,),
                        )
                    ),
                }
            )
            continue

        current = baseline.world
        for name, candidate, metadata, dependencies in _variants(
            case,
            current,
        ):
            full = validate_candidate(
                candidate,
                metadata,
                dependencies,
                current=current,
            )
            incremental = validate_candidate_incremental(
                current,
                candidate,
                metadata,
                dependencies,
            )
            compared += 1
            if not _equivalent(full, incremental):
                mismatches.append(
                    {
                        "seed": seed,
                        "variant": name,
                        "full": _decision_record(full),
                        "incremental": _decision_record(incremental),
                        "vector": to_document(
                            ModelVector(
                                candidate,
                                metadata,
                                dependencies,
                            )
                        ),
                    }
                )

    return {
        "artifact": "structural-full-incremental-sweep-v1",
        "status": "executed",
        "start_seed": start_seed,
        "cases_requested": cases,
        "arity": arity,
        "variants_per_valid_baseline": 6,
        "comparisons": compared,
        "baseline_failures": baseline_failures,
        "mismatches": mismatches,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--start-seed", type=int, default=0)
    parser.add_argument("--cases", type=int, default=32)
    parser.add_argument("--arity", type=int, default=1)
    args = parser.parse_args(argv)
    if args.cases < 0:
        parser.error("--cases must be nonnegative")
    if args.arity < 0:
        parser.error("--arity must be nonnegative")

    result = run_sweep(
        start_seed=args.start_seed,
        cases=args.cases,
        arity=args.arity,
    )
    print(json.dumps(result, sort_keys=True))
    return 0 if not result["baseline_failures"] and not result["mismatches"] else 1


if __name__ == "__main__":
    sys.exit(main())
