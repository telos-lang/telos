"""Fourth-arm witnesses; executed only in the extended temporary project."""
from collections.abc import Callable
from typing import assert_type

import pytest

from aegis.capabilities import Budget, GatedService, RestrictedService, dynamic_gate
from aegis.dispatch import dispatch_job
from aegis.domain import (
    Artifact, Backend, CorrelatedPair, ExpressionArtifact, Job, Key, Pair,
    VectorKernelArtifact, VectorKernelJob,
)
from aegis.mediation import dynamic, validated
from aegis.mediation.callable import replicate_callable
from aegis.mediation.correlated import replicated_build
from aegis.mediation.decorator import Decorator
from aegis.mediation.operations import CompileVectorKernel, Load, defer, replicate_operation
from aegis.services import BuildService, ReplicatedService, Worker

JOB = VectorKernelJob("vector add")
B = Backend.REMOTE
EXPECTED = Pair(VectorKernelArtifact("A", "REMOTE:vector add"),
                VectorKernelArtifact("B", "REMOTE:vector add"))


@pytest.mark.parametrize("factory", [dynamic.replicate, validated.replicate, Decorator])
def test_surface(factory: Callable[[BuildService, BuildService], ReplicatedService]) -> None:
    a, b = Worker("A"), Worker("B")
    service = factory(a, b)
    pair = assert_type(service.build(job=JOB, backend=B), Pair[VectorKernelArtifact])
    assert pair == EXPECTED
    assert service.load(Key(pair.first)) == Pair(pair.first, pair.first)
    assert a.calls == b.calls == 2


def test_callable_and_operation() -> None:
    a, b = Worker("A"), Worker("B")

    def select(service: BuildService) -> Callable[[VectorKernelJob, Backend], VectorKernelArtifact]:
        return service.build

    assert assert_type(replicate_callable(select(a), select(b))(JOB, B),
                       Pair[VectorKernelArtifact]) == EXPECTED
    assert assert_type(replicate_operation(CompileVectorKernel(JOB, B), a, b),
                       Pair[VectorKernelArtifact]) == EXPECTED
    assert replicate_operation(Load(Key(EXPECTED.first)), a, b) == Pair(EXPECTED.first, EXPECTED.first)
    assert assert_type(replicated_build(JOB, B, a, b), Pair[VectorKernelArtifact]) == EXPECTED
    assert a.calls == b.calls == 4


def correlated(job: Job, a: BuildService, b: BuildService) -> CorrelatedPair:
    """Prove the extended union contract against a genuinely broad parameter."""
    return assert_type(replicated_build(job, B, a, b), CorrelatedPair)


def test_dispatch_and_authority() -> None:
    a, b = Worker("A"), Worker("B")
    assert correlated(JOB, a, b) == EXPECTED
    assert isinstance(dispatch_job(JOB, a, B), VectorKernelArtifact)
    for service in (RestrictedService(a), GatedService(a, Budget(1)), dynamic_gate(a, Budget(1))):
        assert service.build(JOB, B) == EXPECTED.first
    budget = Budget(1)
    work = defer(CompileVectorKernel(JOB, B), GatedService(a, budget))
    budget.revoke()
    count = a.calls
    with pytest.raises(PermissionError):
        work()
    assert a.calls == count


def test_invalid_pair() -> None:
    worker = Worker("A")
    mixed: Pair[Artifact] = Pair(EXPECTED.first, ExpressionArtifact("B", "x"))
    service = dynamic.transformed_proxy(worker, lambda invocation: mixed)
    observed: object = service.build(JOB, B).second
    assert isinstance(observed, ExpressionArtifact)

    def handler(invocation: dynamic.Invocation) -> Pair[Artifact]:
        validated.validate_pair(mixed, validated.expected_result(invocation))
        return mixed

    with pytest.raises(TypeError, match="violates selected arm"):
        dynamic.transformed_proxy(worker, handler).build(JOB, B)
    assert worker.calls == 0
