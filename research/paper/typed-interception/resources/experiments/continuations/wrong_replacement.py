"""A retained expression operation rejects a statement argument pack."""

from aegis.argument_mapping import EXPRESSION, ExpressionText
from aegis.continuations import BuildArgs, capture
from aegis.domain import Backend, Statement
from aegis.services import BuildService


def invalid(service: BuildService) -> None:
    retained = capture(EXPRESSION, ExpressionText("x"), "edge", service)
    retained.with_arguments(BuildArgs(Statement("x"), Backend.LOCAL))
