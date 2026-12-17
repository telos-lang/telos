"""First-class typed operations, independent of the overloaded service surface."""

from collections.abc import Callable
from dataclasses import dataclass
from typing import Protocol

from aegis.domain import (
    Artifact,
    Backend,
    Expression,
    ExpressionArtifact,
    Key,
    ModuleArtifact,
    ModuleJob,
    Pair,
    Statement,
    StatementArtifact,
)
from aegis.services import BuildService


class Operation[R](Protocol):
    """Structural result-indexed operation; no explicit inheritance is necessary."""

    def run(self, service: BuildService) -> R:
        """Execute against the supplied compatible receiver."""
        ...


@dataclass(frozen=True, slots=True)
class CompileExpression:
    """Reified expression build operation."""

    job: Expression
    backend: Backend

    def run(self, service: BuildService) -> ExpressionArtifact:
        """Execute the expression-specific overload."""
        return service.build(self.job, self.backend)


@dataclass(frozen=True, slots=True)
class CompileStatement:
    """Reified statement build operation."""

    job: Statement
    backend: Backend

    def run(self, service: BuildService) -> StatementArtifact:
        """Execute the statement-specific overload."""
        return service.build(self.job, self.backend)


@dataclass(frozen=True, slots=True)
class CompileModule:
    """Reified module build operation."""

    job: ModuleJob
    backend: Backend

    def run(self, service: BuildService) -> ModuleArtifact:
        """Execute the module-specific overload."""
        return service.build(self.job, self.backend)


@dataclass(frozen=True, slots=True)
class Load[T: Artifact]:
    """Reified retrieval, preserving the key's generic type."""

    key: Key[T]

    def run(self, service: BuildService) -> T:
        """Execute the generic retrieval operation."""
        return service.load(self.key)


def replicate_operation[R](
    operation: Operation[R], primary: BuildService, secondary: BuildService
) -> Pair[R]:
    """Apply the same result-indexed operation to both receivers."""
    return Pair(operation.run(primary), operation.run(secondary))


def audit[R](operation: Operation[R], log: Callable[[str], None]) -> Operation[R]:
    """Add enter/exit logging without changing the result index."""

    class Audited:
        def run(self, service: BuildService) -> R:
            log("enter")
            try:
                return operation.run(service)
            finally:
                log("exit")

    return Audited()


def defer[R](operation: Operation[R], service: BuildService) -> Callable[[], R]:
    """Capture a receiver and operation; each invocation repeats execution."""

    def invoke() -> R:
        return operation.run(service)

    return invoke
