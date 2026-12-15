"""Two mapped arms collapse to the same exposed input signature."""

from typing import overload

from aegis.domain import ExpressionArtifact, Pair, StatementArtifact


@overload
def build(text: str, endpoint: str) -> Pair[ExpressionArtifact]: ...
@overload
def build(text: str, endpoint: str) -> Pair[StatementArtifact]: ...


def build(text: str, endpoint: str) -> Pair[ExpressionArtifact] | Pair[StatementArtifact]:
    return Pair(ExpressionArtifact("A", text), ExpressionArtifact("B", text))
