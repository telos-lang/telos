"""Two-dimensional scheduling with a product-order applicability diamond.

The registry and result hierarchy are independent of any static overload
checker. Explicit arm execution is shared by all Python baselines.
"""

from collections.abc import Sequence
from dataclasses import dataclass
from typing import Protocol

from aegis.domain import Pair


class Job:
    """General scheduling request."""


class VectorJob(Job):
    """Specialized vector request."""


class Target:
    """General execution target."""


class Accelerator(Target):
    """Specialized accelerator target."""


@dataclass(frozen=True)
class Plan:
    """Broad result contract shared by all four arms."""

    worker: str


@dataclass(frozen=True)
class VectorPlan(Plan):
    """Result of vector-specific scheduling."""


@dataclass(frozen=True)
class AcceleratedPlan(Plan):
    """Result of accelerator-specific scheduling."""


@dataclass(frozen=True)
class IntersectionPlan(VectorPlan, AcceleratedPlan):
    """Result of the unique intersection arm; satisfies both parents."""


@dataclass(frozen=True, slots=True)
class Arm:
    """Runtime evidence reconstructed explicitly from argument and result classes."""

    name: str
    job_type: type[Job]
    target_type: type[Target]
    result_type: type[Plan]

    def applies(self, job: Job, target: Target) -> bool:
        """Check applicability in both dimensions."""
        return isinstance(job, self.job_type) and isinstance(target, self.target_type)

    def dominates(self, other: "Arm") -> bool:
        """Strict product-order dominance; incomparable arms remain incomparable."""
        return (
            issubclass(self.job_type, other.job_type)
            and issubclass(self.target_type, other.target_type)
            and (self.job_type, self.target_type) != (other.job_type, other.target_type)
        )


GENERAL = Arm("general", Job, Target, Plan)
VECTOR = Arm("vector", VectorJob, Target, VectorPlan)
ACCELERATED = Arm("accelerated", Job, Accelerator, AcceleratedPlan)
INTERSECTION = Arm("intersection", VectorJob, Accelerator, IntersectionPlan)
COMPLETE = (GENERAL, VECTOR, ACCELERATED, INTERSECTION)
WITHOUT_INTERSECTION = (GENERAL, VECTOR, ACCELERATED)


def select(arms: Sequence[Arm], job: Job, target: Target) -> Arm:
    """Return the unique maximal applicable arm, independent of registration order."""
    signatures = {(arm.job_type, arm.target_type) for arm in arms}
    if len(signatures) != len(arms):
        raise ValueError("duplicate arm signature")
    for child in arms:
        for parent in arms:
            if child.dominates(parent) and not issubclass(child.result_type, parent.result_type):
                raise ValueError(f"nonmonotone result: {child.name} / {parent.name}")
    applicable = [arm for arm in arms if arm.applies(job, target)]
    maxima = sorted(
        (arm for arm in applicable if not any(other.dominates(arm) for other in applicable)),
        key=lambda arm: arm.name,
    )
    if not maxima:
        raise ValueError("no applicable arm")
    if len(maxima) != 1:
        names = ", ".join(arm.name for arm in maxima)
        raise ValueError(f"ambiguous arms: [{names}]")
    return maxima[0]


class SelectedService(Protocol):
    """Explicit arm-aware receiver API used by the runtime registry baseline."""

    def invoke_selected(self, arm: Arm, job: Job, target: Target) -> Plan:
        """Execute precisely the selected arm, not an independently reselected one."""
        ...


class ArmWorker:
    """Receiver with explicit arm execution and generic result construction."""

    def __init__(self, name: str) -> None:
        self.name = name
        self.calls = 0

    def execute[R: Plan](self, result_type: type[R]) -> R:
        """Construct the arm's typed result and record exactly one invocation."""
        self.calls += 1
        return result_type(self.name)

    def invoke_selected(self, arm: Arm, job: Job, target: Target) -> Plan:
        """Execute precisely the selected arm, after checking its applicability."""
        if not arm.applies(job, target):
            raise ValueError("inapplicable selected arm")
        return self.execute(arm.result_type)


def validate(arm: Arm, pair: Pair[object]) -> None:
    """Check both result components against the selected runtime result class."""
    if not isinstance(pair.first, arm.result_type) or not isinstance(pair.second, arm.result_type):
        raise TypeError(f"violates selected arm: {arm.name}")


def dynamic_replicate(
    arms: Sequence[Arm], first: SelectedService, second: SelectedService, job: Job, target: Target
) -> Pair[Plan]:
    """Resolve before invoking either receiver; validate the resulting pair."""
    arm = select(arms, job, target)
    result = Pair(first.invoke_selected(arm, job, target), second.invoke_selected(arm, job, target))
    validate(arm, result)
    return result
