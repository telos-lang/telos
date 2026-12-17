"""Reject a mixed result under a concrete expression result contract."""

from aegis.domain import ExpressionArtifact, Pair, StatementArtifact


def invalid() -> Pair[ExpressionArtifact]:
    return Pair(ExpressionArtifact("A", "x"), StatementArtifact("B", "y"))
