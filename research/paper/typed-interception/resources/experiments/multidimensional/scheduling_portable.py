"""Portable, explicitly typed arm objects without overlapping overload declarations.

Each result index is retained independently, including both incomparable
parents and their intersection. The caller chooses an arm object explicitly;
this is not a claim that static Python overloads perform native multiple dispatch.
"""

from dataclasses import dataclass

from aegis.domain import Pair
from aegis.scheduling_core import (
    AcceleratedPlan,
    Accelerator,
    Arm,
    ArmWorker,
    IntersectionPlan,
    Job,
    Plan,
    Target,
    VectorJob,
    VectorPlan,
)


@dataclass(frozen=True)
class TypedArm[J: Job, T: Target, R: Plan]:
    """A reified operation with checked input and output type parameters."""

    name: str
    job_type: type[J]
    target_type: type[T]
    result_type: type[R]

    def invoke(self, service: ArmWorker, job: J, target: T) -> R:
        """Check the inputs, then construct the result under its concrete index."""
        if not isinstance(job, self.job_type) or not isinstance(target, self.target_type):
            raise TypeError("inapplicable selected arm")
        return service.execute(self.result_type)

    def descriptor(self) -> Arm:
        """Export erased metadata for runtime applicability selection."""
        return Arm(self.name, self.job_type, self.target_type, self.result_type)


GENERAL = TypedArm("general", Job, Target, Plan)
VECTOR = TypedArm("vector", VectorJob, Target, VectorPlan)
ACCELERATED = TypedArm("accelerated", Job, Accelerator, AcceleratedPlan)
INTERSECTION = TypedArm("intersection", VectorJob, Accelerator, IntersectionPlan)


def replicate[J: Job, T: Target, R: Plan](
    arm: TypedArm[J, T, R], first: ArmWorker, second: ArmWorker, job: J, target: T
) -> Pair[R]:
    """Apply the same explicit result-indexed arm to both receivers."""
    return Pair(arm.invoke(first, job, target), arm.invoke(second, job, target))
