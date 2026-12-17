"""A typed source operation cannot replace its selected result with another arm."""

from aegis.argument_mapping import ExpressionText, Route, lower_expression
from aegis.domain import Backend, Expression, ExpressionArtifact, StatementArtifact
from aegis.services import BuildService


def wrong(service: BuildService, job: Expression, target: Backend) -> StatementArtifact:
    return StatementArtifact("A", job.source)


def invalid() -> Route[ExpressionText, Expression, ExpressionArtifact]:
    return Route[ExpressionText, Expression, ExpressionArtifact](lower_expression, wrong)
