"""Static contracts required to pass independently under both type checkers."""

from collections.abc import Callable
from typing import assert_type

from aegis.domain import (
    Backend,
    CorrelatedPair,
    Expression,
    ExpressionArtifact,
    Job,
    Key,
    Pair,
    Statement,
    StatementArtifact,
)
from aegis.mediation.callable import replicate_callable
from aegis.mediation.correlated import replicated_build
from aegis.mediation.decorator import Decorator
from aegis.mediation.operations import CompileExpression, Load, defer, replicate_operation
from aegis.services import BuildService, ReplicatedService, Worker


def check(
    job: Job, expression: Expression, statement: Statement, key: Key[ExpressionArtifact]
) -> None:
    """Check result correlation for known and union-typed arguments."""
    a: BuildService = Worker("A")
    b: BuildService = Worker("B")
    mapped: ReplicatedService = Decorator(a, b)
    assert_type(mapped.build(expression, Backend.LOCAL), Pair[ExpressionArtifact])
    assert_type(mapped.build(statement, Backend.LOCAL), Pair[StatementArtifact])
    assert_type(mapped.build(job, Backend.LOCAL), CorrelatedPair)
    assert_type(mapped.load(key), Pair[ExpressionArtifact])
    assert_type(replicated_build(job, Backend.LOCAL, a, b), CorrelatedPair)
    op = CompileExpression(expression, Backend.LOCAL)
    assert_type(replicate_operation(op, a, b), Pair[ExpressionArtifact])
    assert_type(replicate_operation(Load(key), a, b), Pair[ExpressionArtifact])
    assert_type(defer(op, a), Callable[[], ExpressionArtifact])

    def first(request: Expression, *, backend: Backend) -> ExpressionArtifact:
        return a.build(request, backend)

    def second(request: Expression, *, backend: Backend) -> ExpressionArtifact:
        return b.build(request, backend)

    fn = replicate_callable(first, second)
    assert_type(fn(expression, backend=Backend.LOCAL), Pair[ExpressionArtifact])
