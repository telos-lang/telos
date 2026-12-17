"""Wrapper-based API restriction, admission and revocation.

These examples do not establish security confinement against unrestricted
Python introspection. Budgets are deliberately single-threaded.
"""

from collections.abc import Callable
from typing import overload

from aegis.domain import (
    Artifact,
    Backend,
    Expression,
    ExpressionArtifact,
    Job,
    Key,
    ModuleArtifact,
    ModuleJob,
    Statement,
    StatementArtifact,
)
from aegis.mediation.dynamic import Invocation, proxy
from aegis.services import BuildService


class Budget:
    """Consume one admission per operation; revocation is irreversible."""

    def __init__(self, remaining: int) -> None:
        self._remaining = remaining
        self._revoked = False

    def revoke(self) -> None:
        """Deny every subsequent admission."""
        self._revoked = True

    def consume(self) -> None:
        """Authorize one invocation or raise PermissionError before execution."""
        if self._revoked or self._remaining <= 0:
            raise PermissionError("invocation denied")
        self._remaining -= 1


class RestrictedService:
    """Expose only permitted operations, with no public administrative method."""

    def __init__(self, target: BuildService) -> None:
        self._target = target

    def _checked[R](self, body: Callable[[], R]) -> R:
        return body()

    @overload
    def build(self, job: Expression, backend: Backend) -> ExpressionArtifact: ...
    @overload
    def build(self, job: Statement, backend: Backend) -> StatementArtifact: ...
    @overload
    def build(self, job: ModuleJob, backend: Backend) -> ModuleArtifact: ...

    def build(self, job: Job, backend: Backend) -> Artifact:
        """Forward the source operation without exposing the administrative API."""
        return self._checked(lambda: self._target.build(job, backend))

    def load[T: Artifact](self, key: Key[T]) -> T:
        """Forward a typed retrieval request."""
        return self._checked(lambda: self._target.load(key))


class GatedService(RestrictedService):
    """A typed restriction wrapper that authorizes each invocation."""

    def __init__(self, target: BuildService, budget: Budget) -> None:
        super().__init__(target)
        self._budget = budget

    def _checked[R](self, body: Callable[[], R]) -> R:
        self._budget.consume()
        return body()


def dynamic_gate(target: BuildService, budget: Budget) -> BuildService:
    """Implement the same budget policy with erased around advice."""

    def handler(invocation: Invocation) -> object:
        budget.consume()
        return invocation.proceed()

    return proxy(target, handler)
