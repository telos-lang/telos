"""A typed expression route cannot lower to a statement."""

from aegis.argument_mapping import ExpressionText, Route, source_expression
from aegis.domain import Expression, ExpressionArtifact, Statement


def wrong(request: ExpressionText) -> Statement:
    return Statement(request.text)


def invalid() -> Route[ExpressionText, Expression, ExpressionArtifact]:
    return Route[ExpressionText, Expression, ExpressionArtifact](wrong, source_expression)
