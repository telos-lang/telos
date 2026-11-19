"""Deterministic generators for typed-interception transformed-route controls.

The generated families are intentionally small. They exercise ordinary least
arm selection, a nonidentity argument map, mapped-result covariance, retained
MappedArmOf provenance, and fixed generic descriptors without cloning the
selector.
"""

from __future__ import annotations

from dataclasses import dataclass
import random

from .core import (
    Arm,
    CallCert,
    DispatchKey,
    DispatchWorld,
    RouteEntry,
    RouteKey,
    TypeGraph,
)
from .interception import ArmTransform, TypeMap


@dataclass(frozen=True)
class GeneratedTransformCase:
    seed: int
    graph: TypeGraph
    source_world: DispatchWorld
    transform: ArmTransform
    exposed_cert: CallCert
    mapped_exact_call: DispatchKey
    source_exact_call: DispatchKey
    expected_source_arm_id: str


def _chain_parents(chain: tuple[str, ...]) -> list[tuple[str, tuple[str, ...]]]:
    rows: list[tuple[str, tuple[str, ...]]] = []
    for index in range(1, len(chain)):
        rows.append((chain[index], (chain[index - 1],)))
    return rows


def generate_transform_chain_case(
    seed: int,
    *,
    depth: int = 3,
    generic: str = "G0",
) -> GeneratedTransformCase:
    """Generate one admitted source route and its nonidentity FA/FR maps.

    Index 0 is broadest and index depth-1 most specific. Declaration order is
    shuffled by seed; semantics must remain order independent. Mapped argument
    types form a disjoint nominal chain, so attempting to preselect a source
    arm from mapped caller values necessarily misses.
    """

    if depth < 2:
        raise ValueError("depth must be at least two")

    source_args = tuple(f"SourceArg{i}" for i in range(depth))
    mapped_args = tuple(f"MappedArg{i}" for i in range(depth))
    source_results = tuple(f"SourceResult{i}" for i in range(depth))
    mapped_results = tuple(f"MappedResult{i}" for i in range(depth))

    graph = TypeGraph(
        types=(
            "Builder",
            *source_args,
            *mapped_args,
            *source_results,
            *mapped_results,
        ),
        parents=tuple(
            _chain_parents(source_args)
            + _chain_parents(mapped_args)
            + _chain_parents(source_results)
            + _chain_parents(mapped_results)
        ),
        runtime_types=(
            "Builder",
            *source_args,
            *mapped_args,
            *source_results,
            *mapped_results,
        ),
    )

    arms = [
        Arm(
            arm_id=f"arm-{index}",
            parameters=(source_args[index],),
            result=source_results[index],
            binding_id=f"binding-{index}",
            body_digest=f"body-{index}",
        )
        for index in range(depth)
    ]
    random.Random(seed).shuffle(arms)

    source_world = DispatchWorld(
        graph=graph,
        entries=(
            RouteEntry(
                RouteKey("Builder", "dispatch"),
                tuple(arms),
            ),
        ),
        generic_descriptors=(None, generic),
        world_id=f"typed-interception-generated-{seed}",
    )

    transform = ArmTransform(
        argument_map=TypeMap(tuple(zip(source_args, mapped_args))),
        result_map=TypeMap(tuple(zip(source_results, mapped_results))),
    )

    exposed_cert = CallCert(
        receiver_bound="Builder",
        selector="dispatch",
        argument_bounds=(mapped_args[0],),
        result_bound=mapped_results[0],
        generic_descriptor=generic,
        cert_id=f"mapped-cert-{seed}",
    )

    return GeneratedTransformCase(
        seed=seed,
        graph=graph,
        source_world=source_world,
        transform=transform,
        exposed_cert=exposed_cert,
        mapped_exact_call=DispatchKey(
            "Builder",
            "dispatch",
            (mapped_args[-1],),
            generic,
        ),
        source_exact_call=DispatchKey(
            "Builder",
            "dispatch",
            (source_args[-1],),
            generic,
        ),
        expected_source_arm_id=f"arm-{depth - 1}",
    )
