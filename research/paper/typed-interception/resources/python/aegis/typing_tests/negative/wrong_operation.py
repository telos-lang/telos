"""Reject an operation with the wrong result index."""

from aegis.domain import ExpressionArtifact, StatementArtifact
from aegis.mediation.operations import Operation
from aegis.services import BuildService


class Invalid:
    def run(self, service: BuildService) -> StatementArtifact:
        return StatementArtifact("A", "x")


def invalid() -> Operation[ExpressionArtifact]:
    return Invalid()
