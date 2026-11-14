"""Deterministic finite-world generators for research-model differential tests."""

from __future__ import annotations

from dataclasses import dataclass
import random

from .core import Arm, DispatchWorld, RouteEntry, RouteKey, TypeGraph
from .projection import BindingMetadata
from .semantic import StructuralCallCert


@dataclass(frozen=True)
class GeneratedCase:
    seed: int
    graph: TypeGraph
    world: DispatchWorld
    certificate: StructuralCallCert
    metadata: tuple[BindingMetadata, ...]


def generate_chain_case(
    seed: int,
    *,
    receiver_depth: int = 3,
    argument_depth: int = 3,
    result_depth: int = 3,
    arity: int = 1,
    arm_count: int | None = None,
) -> GeneratedCase:
    """Generate a valid nested-specificity world with a complete Call certificate.

    Separate nominal chains are used for receivers, arguments, and results so
    result covariance cannot accidentally be justified by parameter identity.
    The seed controls declaration order only; semantics must be order
    independent.
    """

    if receiver_depth < 1 or argument_depth < 1 or result_depth < 1:
        raise ValueError("all chain depths must be positive")
    if arity < 0:
        raise ValueError("arity must be nonnegative")

    receiver_types = tuple(f"Receiver{i}" for i in range(receiver_depth))
    argument_types = tuple(f"Arg{i}" for i in range(argument_depth))
    result_types = tuple(f"Result{i}" for i in range(result_depth))
    types = ("Object",) + receiver_types + argument_types + result_types

    parents: list[tuple[str, tuple[str, ...]]] = []
    for chain in (receiver_types, argument_types, result_types):
        parents.append((chain[0], ("Object",)))
        for index in range(1, len(chain)):
            parents.append((chain[index], (chain[index - 1],)))

    graph = TypeGraph(
        types=types,
        parents=tuple(parents),
        runtime_types=receiver_types + argument_types + result_types,
    )

    maximum_arms = 1 if arity == 0 else min(argument_depth, result_depth)
    count = maximum_arms if arm_count is None else arm_count
    if count < 1 or count > maximum_arms:
        raise ValueError("arm_count must fit argument/result chain depths")

    arms = [
        Arm(
            arm_id=f"arm-{index}",
            parameters=(argument_types[index],) * arity,
            result=result_types[index],
            binding_id=f"binding-{index}",
            body_digest=f"body-digest-{index}",
        )
        for index in range(count)
    ]
    rng = random.Random(seed)
    rng.shuffle(arms)

    entries = tuple(
        RouteEntry(
            RouteKey(receiver, "dispatch"),
            tuple(arms),
        )
        for receiver in receiver_types
    )
    world = DispatchWorld(
        graph=graph,
        entries=entries,
        generic_descriptors=(None, "G0"),
        world_id=f"generated-{seed}",
    )

    certificate = StructuralCallCert.emit(
        graph,
        cert_id=f"generated-cert-{seed}",
        receiver_bound=receiver_types[0],
        selector="dispatch",
        argument_bounds=(argument_types[0],) * arity,
        generic=None,
        result_bound=result_types[0],
    )

    metadata = tuple(
        BindingMetadata(
            binding_id=f"binding-{index}",
            body_id=f"body-{index}",
            body_digest=f"body-digest-{index}",
        )
        for index in range(count)
    )

    return GeneratedCase(
        seed=seed,
        graph=graph,
        world=world,
        certificate=certificate,
        metadata=metadata,
    )
