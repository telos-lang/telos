"""Overloaded structural service contracts and deterministic worker implementation.

Overloads communicate static signatures; the executable implementation selects
the branch explicitly. The common implementation return union does not itself
prove each branch implements its declared overload.
"""

from typing import Protocol, assert_never, final, overload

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


class BuildService(Protocol):
    """Ordinary source surface with branch-specific and generic results."""

    @overload
    def build(self, job: Expression, backend: Backend) -> ExpressionArtifact: ...
    @overload
    def build(self, job: Statement, backend: Backend) -> StatementArtifact: ...
    @overload
    def build(self, job: ModuleJob, backend: Backend) -> ModuleArtifact: ...

    def build(self, job: Job, backend: Backend) -> Artifact:
        """Compile the supplied request using its corresponding result contract."""
        ...

    def load[T: Artifact](self, key: Key[T]) -> T:
        """Return the value indexed by the retrieval key."""
        ...


class ReplicatedService(Protocol):
    """Manually mapped surface with one pair result per source overload."""

    @overload
    def build(self, job: Expression, backend: Backend) -> Pair[ExpressionArtifact]: ...
    @overload
    def build(self, job: Statement, backend: Backend) -> Pair[StatementArtifact]: ...
    @overload
    def build(self, job: ModuleJob, backend: Backend) -> Pair[ModuleArtifact]: ...

    def build(self, job: Job, backend: Backend) -> CorrelatedPair:
        """Replicate a build, retaining the declared branch correlation."""
        ...

    def load[T: Artifact](self, key: Key[T]) -> Pair[T]:
        """Replicate generic artifact retrieval."""
        ...


@final
class Worker:
    """Single-threaded worker with exactly observable invocation counts."""

    def __init__(self, name: str) -> None:
        self.name = name
        self.calls = 0
        self.stopped = False

    def _execute(self, job: Job, backend: Backend) -> str:
        if self.stopped:
            raise RuntimeError("worker stopped")
        self.calls += 1
        return f"{backend.value}:{job.source}"

    @overload
    def build(self, job: Expression, backend: Backend) -> ExpressionArtifact: ...
    @overload
    def build(self, job: Statement, backend: Backend) -> StatementArtifact: ...
    @overload
    def build(self, job: ModuleJob, backend: Backend) -> ModuleArtifact: ...

    def build(self, job: Job, backend: Backend) -> Artifact:
        """Dispatch by concrete job type, producing deterministic tagged output."""
        match job:
            case Expression():
                return ExpressionArtifact(self.name, self._execute(job, backend))
            case Statement():
                return StatementArtifact(self.name, self._execute(job, backend))
            case ModuleJob():
                return ModuleArtifact(self.name, self._execute(job, backend))
            case _:
                assert_never(job)

    def load[T: Artifact](self, key: Key[T]) -> T:
        """Return the key's value; like Java, retrieval remains possible after shutdown."""
        self.calls += 1
        return key.value

    def shutdown(self) -> None:
        """Stop subsequent builds."""
        self.stopped = True
