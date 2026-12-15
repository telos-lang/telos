"""Explicit typed forwarding decorator for the manually mapped service protocol."""

from typing import assert_never, overload

from aegis.domain import (
    Artifact,
    Backend,
    CorrelatedPair,
    Expression,
    ExpressionArtifact,
    Job,
    Key,
    ModuleArtifact,
    ModuleJob,
    Pair,
    Statement,
    StatementArtifact,
)
from aegis.services import BuildService


class Decorator:
    """Replicate all source operations while keeping explicit overload contracts."""

    def __init__(self, primary: BuildService, secondary: BuildService) -> None:
        self._primary = primary
        self._secondary = secondary

    @overload
    def build(self, job: Expression, backend: Backend) -> Pair[ExpressionArtifact]: ...
    @overload
    def build(self, job: Statement, backend: Backend) -> Pair[StatementArtifact]: ...
    @overload
    def build(self, job: ModuleJob, backend: Backend) -> Pair[ModuleArtifact]: ...

    def build(self, job: Job, backend: Backend) -> CorrelatedPair:
        """Narrow arguments first so each branch constructs a homogeneous pair."""
        match job:
            case Expression():
                return Pair(self._primary.build(job, backend), self._secondary.build(job, backend))
            case Statement():
                return Pair(self._primary.build(job, backend), self._secondary.build(job, backend))
            case ModuleJob():
                return Pair(self._primary.build(job, backend), self._secondary.build(job, backend))
            case _:
                assert_never(job)

    def load[T: Artifact](self, key: Key[T]) -> Pair[T]:
        """Forward both loads under the same key index."""
        return Pair(self._primary.load(key), self._secondary.load(key))
