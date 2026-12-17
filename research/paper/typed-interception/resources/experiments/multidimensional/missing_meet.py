"""Exploratory probe: overlapping overloads without an explicit meet."""

from typing import overload

from aegis.scheduling_core import (
    AcceleratedPlan,
    Accelerator,
    Job,
    Plan,
    Target,
    VectorJob,
    VectorPlan,
)


@overload
def schedule(job: VectorJob, target: Target) -> VectorPlan: ...
@overload
def schedule(job: Job, target: Accelerator) -> AcceleratedPlan: ...
@overload
def schedule(job: Job, target: Target) -> Plan: ...


def schedule(job: Job, target: Target) -> Plan:
    if isinstance(job, VectorJob):
        return VectorPlan("A")
    if isinstance(target, Accelerator):
        return AcceleratedPlan("A")
    return Plan("A")
