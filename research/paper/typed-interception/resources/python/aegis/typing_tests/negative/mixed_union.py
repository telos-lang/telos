"""Reject a mixed pair even though both components belong to Artifact."""

from aegis.domain import Artifact, CorrelatedPair, ExpressionArtifact, Pair, StatementArtifact


def invalid() -> CorrelatedPair:
    mixed: Pair[Artifact] = Pair(ExpressionArtifact("A", "x"), StatementArtifact("B", "y"))
    return mixed
