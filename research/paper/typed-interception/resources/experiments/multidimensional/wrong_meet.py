"""Expected static rejection: parent results do not satisfy the intersection."""

from aegis.domain import Pair
from aegis.scheduling_core import AcceleratedPlan, IntersectionPlan, VectorPlan


def invalid() -> Pair[IntersectionPlan]:
    return Pair(VectorPlan("A"), AcceleratedPlan("B"))
