"""Runtime and positive static witnesses for overlapping two-argument dispatch."""

from itertools import permutations
from typing import assert_type

import pytest
from aegis.domain import Pair
from aegis.mediation.callable import replicate_callable
from aegis.scheduling import Service, Worker, typed_replicate
from aegis.scheduling_core import (
    ACCELERATED,
    COMPLETE,
    GENERAL,
    INTERSECTION,
    VECTOR,
    WITHOUT_INTERSECTION,
    AcceleratedPlan,
    Accelerator,
    IntersectionPlan,
    Job,
    Plan,
    Target,
    VectorJob,
    VectorPlan,
    dynamic_replicate,
    select,
    validate,
)


def test_matrix_all_registration_orders() -> None:
    for order in permutations(COMPLETE):
        assert select(order, Job(), Target()) == GENERAL
        assert select(order, VectorJob(), Target()) == VECTOR
        assert select(order, Job(), Accelerator()) == ACCELERATED
        assert select(order, VectorJob(), Accelerator()) == INTERSECTION


def test_missing_meet_and_no_side_effects() -> None:
    a, b = Worker("A"), Worker("B")
    for order in permutations(WITHOUT_INTERSECTION):
        with pytest.raises(ValueError, match=r"ambiguous arms: \[accelerated, vector\]"):
            dynamic_replicate(order, a, b, VectorJob(), Accelerator())
    with pytest.raises(ValueError, match="no applicable arm"):
        dynamic_replicate((), a, b, Job(), Target())
    with pytest.raises(ValueError, match="duplicate arm signature"):
        dynamic_replicate((GENERAL, GENERAL), a, b, Job(), Target())
    assert a.calls == b.calls == 0


def broad(service: Service, job: Job, target: Target) -> Plan:
    """The caller has only broad static argument types."""
    return assert_type(service.schedule(job, target), Plan)


def test_runtime_and_static_selection() -> None:
    a, b = Worker("A"), Worker("B")
    job, target = VectorJob(), Accelerator()
    assert type(broad(a, job, target)) is IntersectionPlan
    direct = assert_type(a.schedule(job, target), IntersectionPlan)
    assert direct == IntersectionPlan("A")
    pair = assert_type(typed_replicate(a, b, job, target), Pair[IntersectionPlan])
    assert pair == Pair(IntersectionPlan("A"), IntersectionPlan("B"))
    assert dynamic_replicate(COMPLETE, a, b, job, target) == pair
    assert a.calls == 4 and b.calls == 2


def test_typed_matrix() -> None:
    a, b = Worker("A"), Worker("B")
    assert assert_type(typed_replicate(a, b, Job(), Target()), Pair[Plan]) == Pair(
        Plan("A"), Plan("B")
    )
    assert assert_type(typed_replicate(a, b, VectorJob(), Target()), Pair[VectorPlan]) == Pair(
        VectorPlan("A"), VectorPlan("B")
    )
    assert assert_type(typed_replicate(a, b, Job(), Accelerator()), Pair[AcceleratedPlan]) == Pair(
        AcceleratedPlan("A"), AcceleratedPlan("B")
    )
    assert assert_type(
        typed_replicate(a, b, VectorJob(), Accelerator()), Pair[IntersectionPlan]
    ) == Pair(IntersectionPlan("A"), IntersectionPlan("B"))
    assert a.calls == b.calls == 4


def test_selected_contract_not_broad_contract() -> None:
    mixed: Pair[Plan] = Pair(VectorPlan("A"), AcceleratedPlan("B"))
    validate(GENERAL, mixed)
    with pytest.raises(TypeError, match="violates selected arm: intersection"):
        validate(INTERSECTION, mixed)
    validate(INTERSECTION, Pair(IntersectionPlan("A"), IntersectionPlan("B")))


def test_callable_runtime() -> None:
    a, b = Worker("A"), Worker("B")

    # Concrete meet specialization is valid under both checkers.
    def first(job: VectorJob, target: Accelerator) -> IntersectionPlan:
        return a.schedule(job, target)

    def second(job: VectorJob, target: Accelerator) -> IntersectionPlan:
        return b.schedule(job, target)

    mapped = replicate_callable(first, second)
    assert assert_type(mapped(VectorJob(), Accelerator()), Pair[IntersectionPlan]) == Pair(
        IntersectionPlan("A"), IntersectionPlan("B")
    )
    assert a.calls == b.calls == 1


def test_selected_fallback_not_reselection() -> None:
    """Removing specialized arms changes which body executes, not merely validation."""
    a, b = Worker("A"), Worker("B")
    pair = dynamic_replicate((GENERAL,), a, b, VectorJob(), Accelerator())
    assert type(pair.first) is Plan and type(pair.second) is Plan
    assert a.calls == b.calls == 1


def test_invalid_receiver_rejected_before_delivery() -> None:
    """A structurally compatible receiver may still violate the dynamic contract."""
    from aegis.scheduling_core import Arm

    class Wrong:
        def invoke_selected(self, arm: Arm, job: Job, target: Target) -> Plan:
            return VectorPlan("B")

    a = Worker("A")
    with pytest.raises(TypeError, match="violates selected arm: intersection"):
        dynamic_replicate(COMPLETE, a, Wrong(), VectorJob(), Accelerator())
    assert a.calls == 1


def test_nonmonotone_result_rejected() -> None:
    """An intersection must satisfy both parent contracts, before execution."""
    from aegis.scheduling_core import Arm

    a, b = Worker("A"), Worker("B")
    bad = Arm("bad-meet", VectorJob, Accelerator, VectorPlan)
    with pytest.raises(ValueError, match="nonmonotone result: bad-meet / accelerated"):
        dynamic_replicate((GENERAL, VECTOR, ACCELERATED, bad), a, b, VectorJob(), Accelerator())
    assert a.calls == b.calls == 0
