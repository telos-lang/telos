"""Qualify explicit arm objects independently of overloaded-callable inference."""

from typing import assert_type

from aegis.domain import Pair
from aegis.scheduling_core import (
    COMPLETE,
    AcceleratedPlan,
    Accelerator,
    ArmWorker,
    IntersectionPlan,
    Job,
    Plan,
    Target,
    VectorJob,
    VectorPlan,
    select,
)
from aegis.scheduling_portable import (
    ACCELERATED,
    GENERAL,
    INTERSECTION,
    VECTOR,
    replicate,
)


def test_explicit_arm_contracts() -> None:
    a, b = ArmWorker("A"), ArmWorker("B")
    assert assert_type(replicate(GENERAL, a, b, Job(), Target()), Pair[Plan]) == Pair(
        Plan("A"), Plan("B")
    )
    assert assert_type(replicate(VECTOR, a, b, VectorJob(), Target()), Pair[VectorPlan]) == Pair(
        VectorPlan("A"), VectorPlan("B")
    )
    assert assert_type(
        replicate(ACCELERATED, a, b, Job(), Accelerator()), Pair[AcceleratedPlan]
    ) == Pair(AcceleratedPlan("A"), AcceleratedPlan("B"))
    assert assert_type(
        replicate(INTERSECTION, a, b, VectorJob(), Accelerator()), Pair[IntersectionPlan]
    ) == Pair(IntersectionPlan("A"), IntersectionPlan("B"))
    assert a.calls == b.calls == 4


def test_explicit_metadata() -> None:
    descriptors = tuple(arm.descriptor() for arm in (GENERAL, VECTOR, ACCELERATED, INTERSECTION))
    assert descriptors == COMPLETE
    assert select(descriptors, VectorJob(), Accelerator()) == INTERSECTION.descriptor()
