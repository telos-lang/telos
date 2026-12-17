"""Investigate whether a checker proves correlation inside a union-return body."""

from typing import overload

from aegis.domain import Artifact, Expression, ExpressionArtifact, Statement, StatementArtifact


@overload
def wrong(job: Expression) -> ExpressionArtifact: ...
@overload
def wrong(job: Statement) -> StatementArtifact: ...


def wrong(job: Expression | Statement) -> Artifact:
    if isinstance(job, Expression):
        return StatementArtifact("A", job.source)
    return ExpressionArtifact("A", job.source)


if __name__ == "__main__":
    # Both annotations promise the opposite artifact class at these call sites.
    print("Expression overload actually returned:", type(wrong(Expression("x"))).__name__)
    print("Statement overload actually returned:", type(wrong(Statement("x"))).__name__)
