"""Explicit armwise transformation preserving the union of homogeneous pairs."""

from typing import assert_never, overload

from aegis.domain import (
    Backend,
    CorrelatedPair,
    Expression,
    ExpressionArtifact,
    Job,
    ModuleArtifact,
    ModuleJob,
    Pair,
    Statement,
    StatementArtifact,
)
from aegis.mediation.operations import (
    CompileExpression,
    CompileModule,
    CompileStatement,
    replicate_operation,
)
from aegis.services import BuildService


@overload
def replicated_build(
    job: Expression, backend: Backend, primary: BuildService, secondary: BuildService
) -> Pair[ExpressionArtifact]: ...
@overload
def replicated_build(
    job: Statement, backend: Backend, primary: BuildService, secondary: BuildService
) -> Pair[StatementArtifact]: ...
@overload
def replicated_build(
    job: ModuleJob, backend: Backend, primary: BuildService, secondary: BuildService
) -> Pair[ModuleArtifact]: ...


def replicated_build(
    job: Job, backend: Backend, primary: BuildService, secondary: BuildService
) -> CorrelatedPair:
    """Narrow before mapping, not after widening to the common artifact union."""
    match job:
        case Expression():
            return replicate_operation(CompileExpression(job, backend), primary, secondary)
        case Statement():
            return replicate_operation(CompileStatement(job, backend), primary, secondary)
        case ModuleJob():
            return replicate_operation(CompileModule(job, backend), primary, secondary)
        case _:
            assert_never(job)
