"""Investigate generic callable mapping of the entire overlapping overload family."""

from typing import assert_type

from aegis.domain import Pair
from aegis.mediation.callable import replicate_callable
from aegis.scheduling import Service
from aegis.scheduling_core import (
    AcceleratedPlan,
    Accelerator,
    IntersectionPlan,
    Job,
    Plan,
    Target,
    VectorJob,
    VectorPlan,
)


def probe(a: Service, b: Service, job: Job, target: Target) -> None:
    mapped = replicate_callable(a.schedule, b.schedule)
    assert_type(mapped(VectorJob(), Accelerator()), Pair[IntersectionPlan])
    assert_type(mapped(VectorJob(), Target()), Pair[VectorPlan])
    assert_type(mapped(Job(), Accelerator()), Pair[AcceleratedPlan])
    assert_type(mapped(job, target), Pair[Plan])
