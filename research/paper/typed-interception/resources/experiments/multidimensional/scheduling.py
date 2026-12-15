"""Full overlapping overload family; qualified independently by each checker.

Pyright accepts the declared intersection and incomparable parent results.
The strict mypy probe reports overlap despite the explicit intersection.
No checker diagnostics are suppressed.
"""

from typing import Protocol, overload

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


class Service(Protocol):
    """Most-specific overload first; all overlapping results are compatible."""

    @overload
    def schedule(self, job: VectorJob, target: Accelerator) -> IntersectionPlan: ...
    @overload
    def schedule(self, job: VectorJob, target: Target) -> VectorPlan: ...
    @overload
    def schedule(self, job: Job, target: Accelerator) -> AcceleratedPlan: ...
    @overload
    def schedule(self, job: Job, target: Target) -> Plan: ...

    def schedule(self, job: Job, target: Target) -> Plan:
        """Schedule a request against a target."""
        ...


class Worker(ArmWorker):
    """Runtime dispatch using the explicit registry; no declaration-order tie break."""

    @overload
    def schedule(self, job: VectorJob, target: Accelerator) -> IntersectionPlan: ...
    @overload
    def schedule(self, job: VectorJob, target: Target) -> VectorPlan: ...
    @overload
    def schedule(self, job: Job, target: Accelerator) -> AcceleratedPlan: ...
    @overload
    def schedule(self, job: Job, target: Target) -> Plan: ...

    def schedule(self, job: Job, target: Target) -> Plan:
        """Use the selected result class rather than a first-match branch order."""
        arm = select(COMPLETE, job, target)
        return self.invoke_selected(arm, job, target)


@overload
def typed_replicate(
    first: Service, second: Service, job: VectorJob, target: Accelerator
) -> Pair[IntersectionPlan]: ...
@overload
def typed_replicate(
    first: Service, second: Service, job: VectorJob, target: Target
) -> Pair[VectorPlan]: ...
@overload
def typed_replicate(
    first: Service, second: Service, job: Job, target: Accelerator
) -> Pair[AcceleratedPlan]: ...
@overload
def typed_replicate(first: Service, second: Service, job: Job, target: Target) -> Pair[Plan]: ...


def typed_replicate(first: Service, second: Service, job: Job, target: Target) -> Pair[Plan]:
    """Explicit typed mapping; the broad fallback admits the broad pair type.

    The overloaded public surface gives callers precise contracts, but the
    implementation body is checked against its common return type. This is
    not an implementation-side proof of each arm.
    """
    if isinstance(job, VectorJob) and isinstance(target, Accelerator):
        return Pair(first.schedule(job, target), second.schedule(job, target))
    if isinstance(job, VectorJob):
        return Pair(first.schedule(job, target), second.schedule(job, target))
    if isinstance(target, Accelerator):
        return Pair(first.schedule(job, target), second.schedule(job, target))
    return Pair(first.schedule(job, target), second.schedule(job, target))
