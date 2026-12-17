"""Reject an unrelated deferred result type."""

from collections.abc import Callable

from aegis.domain import Backend, Expression, StatementArtifact
from aegis.mediation.operations import CompileExpression, defer
from aegis.services import BuildService


def invalid(service: BuildService) -> Callable[[], StatementArtifact]:
    return defer(CompileExpression(Expression("x"), Backend.LOCAL), service)
