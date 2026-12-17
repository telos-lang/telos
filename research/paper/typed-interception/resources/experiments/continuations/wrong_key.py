"""Generic retrieval retains the concrete key index."""

from aegis.argument_mapping import Ticket
from aegis.continuations import capture_load
from aegis.domain import ExpressionArtifact, Key, StatementArtifact
from aegis.services import BuildService


def invalid(service: BuildService) -> None:
    retained = capture_load(Ticket("read", Key(ExpressionArtifact("A", "x"))), service)
    retained.with_arguments(Key(StatementArtifact("A", "x")))
