"""Member-by-member Python mapping without repeating overload declarations.

This is not a general arbitrary-interface mapper: each member is named once.
The checker must infer its entire transformed callable type, including the
generic load method. Both implementations and negative controls use the same
unchanged generic ParamSpec combinator.
"""

from typing import assert_type

from aegis.domain import (
    Backend, CorrelatedPair, Expression, ExpressionArtifact, Job, Key,
    ModuleArtifact, ModuleJob, Pair, Statement, StatementArtifact,
)
from aegis.mediation.callable import replicate_callable
from aegis.services import BuildService, ReplicatedService, Worker


class InferredSurface:
    """Map each source member once; no manually written mapped overloads."""

    def __init__(self, primary: BuildService, secondary: BuildService) -> None:
        self.build = replicate_callable(primary.build, secondary.build)
        self.load = replicate_callable(primary.load, secondary.load)


def contracts(surface: InferredSurface, job: Job, key: Key[ExpressionArtifact]) -> None:
    """Check concrete results, a broad job, generic load and structural conformance."""
    assert_type(surface.build(Expression("e"), Backend.LOCAL), Pair[ExpressionArtifact])
    assert_type(surface.build(Statement("s"), Backend.LOCAL), Pair[StatementArtifact])
    assert_type(surface.build(ModuleJob("m"), Backend.LOCAL), Pair[ModuleArtifact])
    assert_type(surface.build(job=job, backend=Backend.LOCAL), CorrelatedPair)
    assert_type(surface.load(key), Pair[ExpressionArtifact])
    assert_type(surface.load(Key(StatementArtifact("A", "s"))), Pair[StatementArtifact])
    conforming: ReplicatedService = surface
    assert_type(conforming.build(job, Backend.LOCAL), CorrelatedPair)


def main() -> None:
    """Qualify behavior independently of static inference."""
    a, b = Worker("A"), Worker("B")
    surface = InferredSurface(a, b)
    e = surface.build(Expression("e"), Backend.LOCAL)
    s = surface.build(Statement("s"), Backend.LOCAL)
    m = surface.build(ModuleJob("m"), Backend.REMOTE)
    assert e == Pair(ExpressionArtifact("A", "LOCAL:e"), ExpressionArtifact("B", "LOCAL:e"))
    assert s == Pair(StatementArtifact("A", "LOCAL:s"), StatementArtifact("B", "LOCAL:s"))
    assert m == Pair(ModuleArtifact("A", "REMOTE:m"), ModuleArtifact("B", "REMOTE:m"))
    assert surface.load(Key(ExpressionArtifact("A", "e"))) == Pair(
        ExpressionArtifact("A", "e"), ExpressionArtifact("A", "e")
    )
    assert a.calls == b.calls == 4
    print("PASS: member-wise inferred Python surface")


if __name__ == "__main__":
    main()
