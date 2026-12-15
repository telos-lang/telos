"""Native standard-library runtime dispatch, independently of overload typing."""

from functools import singledispatch

from aegis.domain import Artifact, Backend, Expression, Job, ModuleJob, Statement
from aegis.services import BuildService


@singledispatch
def dispatch(job: object, service: BuildService, backend: Backend) -> Artifact:
    """Select the registered implementation by the first argument's runtime type."""
    raise TypeError(f"unsupported job: {type(job).__name__}")


@dispatch.register
def _expression(job: Expression, service: BuildService, backend: Backend) -> Artifact:
    return service.build(job, backend)


@dispatch.register
def _statement(job: Statement, service: BuildService, backend: Backend) -> Artifact:
    return service.build(job, backend)


@dispatch.register
def _module(job: ModuleJob, service: BuildService, backend: Backend) -> Artifact:
    return service.build(job, backend)


def dispatch_job(job: Job, service: BuildService, backend: Backend) -> Artifact:
    """Typed entry point to the runtime registration mechanism."""
    return dispatch(job, service, backend)
