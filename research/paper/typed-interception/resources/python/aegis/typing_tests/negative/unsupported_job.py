"""Reject a job outside the modeled family."""

from aegis.domain import Backend
from aegis.services import BuildService


def invalid(service: BuildService) -> None:
    service.build(object(), Backend.LOCAL)
