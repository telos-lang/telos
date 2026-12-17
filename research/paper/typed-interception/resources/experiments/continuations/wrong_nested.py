"""The nested transformed result retains the expression index."""

from aegis.argument_mapping import EXPRESSION, ExpressionText
from aegis.continuations import Envelope, capture
from aegis.domain import Pair, StatementArtifact
from aegis.services import BuildService


def invalid(service: BuildService) -> Envelope[Pair[StatementArtifact]]:
    retained = capture(EXPRESSION, ExpressionText("x"), "edge", service)
    return retained.replicate(service).map(Envelope).proceed()
