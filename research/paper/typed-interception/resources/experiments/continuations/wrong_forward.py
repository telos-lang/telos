"""Forwarding requires a compatible source receiver."""

from aegis.argument_mapping import EXPRESSION, ExpressionText
from aegis.continuations import capture
from aegis.services import BuildService


def invalid(service: BuildService) -> None:
    retained = capture(EXPRESSION, ExpressionText("x"), "edge", service)
    retained.forward(object())
