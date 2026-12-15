"""Runtime witnesses independent of the static checker qualification."""

from collections.abc import Callable
from typing import cast

import pytest

from aegis.capabilities import Budget, GatedService, RestrictedService, dynamic_gate
from aegis.dispatch import dispatch, dispatch_job
from aegis.domain import (
    Artifact,
    Backend,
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
from aegis.mediation import dynamic, validated
from aegis.mediation.callable import replicate_callable
from aegis.mediation.correlated import replicated_build
from aegis.mediation.decorator import Decorator
from aegis.mediation.operations import (
    CompileExpression,
    CompileModule,
    CompileStatement,
    Load,
    audit,
    defer,
    replicate_operation,
)
from aegis.services import BuildService, ReplicatedService, Worker

B = Backend.LOCAL
E = Expression("1+2")
S = Statement("return 1")
M = ModuleJob("export main")


@pytest.mark.parametrize(
    "job, expected", [(E, ExpressionArtifact), (S, StatementArtifact), (M, ModuleArtifact)]
)
def test_dispatch(job: Job, expected: type[Artifact]) -> None:
    worker = Worker("A")
    assert type(worker.build(job, B)) is expected
    assert type(dispatch_job(job, worker, B)) is expected
    assert worker.calls == 2


@pytest.mark.parametrize("factory", [dynamic.replicate, validated.replicate, Decorator])
def test_replication(factory: Callable[[BuildService, BuildService], ReplicatedService]) -> None:
    a, b = Worker("A"), Worker("B")
    service = factory(a, b)
    e = service.build(E, B)
    s = service.build(backend=B, job=S)
    m = service.build(M, backend=B)
    assert e == Pair(ExpressionArtifact("A", "LOCAL:1+2"), ExpressionArtifact("B", "LOCAL:1+2"))
    assert s == Pair(
        StatementArtifact("A", "LOCAL:return 1"), StatementArtifact("B", "LOCAL:return 1")
    )
    assert m == Pair(
        ModuleArtifact("A", "LOCAL:export main"), ModuleArtifact("B", "LOCAL:export main")
    )
    assert service.load(key=Key(e.first)) == Pair(e.first, e.first)
    assert a.calls == b.calls == 4


def test_paramspec() -> None:
    a, b = Worker("A"), Worker("B")

    def first(job: Expression, *, backend: Backend = B) -> ExpressionArtifact:
        return a.build(job, backend)

    def second(job: Expression, *, backend: Backend = B) -> ExpressionArtifact:
        return b.build(job, backend)

    build = replicate_callable(first, second)
    assert build(E) == Pair(a.build(E, B), b.build(E, B))
    assert build(job=E, backend=B).second.worker == "B"


def test_operations_and_correlated_union() -> None:
    a, b = Worker("A"), Worker("B")
    result = replicate_operation(CompileExpression(E, B), a, b)
    assert result.first.worker == "A" and result.second.worker == "B"
    assert replicate_operation(Load(Key(result.first)), a, b) == Pair(result.first, result.first)
    jobs: tuple[Job, ...] = (E, S, M)
    for job in jobs:
        pair = replicated_build(job, B, a, b)
        assert type(pair.first) is type(pair.second)
    assert a.calls == b.calls == 5


def test_nested_audit_and_exception() -> None:
    worker = Worker("A")
    log: list[str] = []
    inner = dynamic.proxy(worker, dynamic.audit(lambda msg: log.append("inner:" + msg)))
    outer = dynamic.proxy(inner, dynamic.audit(lambda msg: log.append("outer:" + msg)))
    expected = ["outer:enter:build", "inner:enter:build", "inner:exit:build", "outer:exit:build"]
    assert outer.build(E, B).worker == "A"
    assert log == expected
    log.clear()
    worker.shutdown()
    with pytest.raises(RuntimeError, match="worker stopped"):
        outer.build(E, B)
    assert log == expected


def test_typed_audit() -> None:
    log: list[str] = []
    op = audit(CompileExpression(E, B), log.append)
    assert op.run(Worker("A")).worker == "A"
    assert log == ["enter", "exit"]


def test_wrong_dynamic_result() -> None:
    service = dynamic.proxy(Worker("A"), lambda invocation: "wrong")
    actual: object = service.build(E, B)
    assert actual == "wrong"


def test_mixed_pair_and_explicit_validation() -> None:
    mixed: Pair[Artifact] = Pair(ExpressionArtifact("A", "x"), StatementArtifact("B", "y"))
    worker = Worker("A")
    service = dynamic.transformed_proxy(worker, lambda invocation: mixed)
    accepted = service.build(E, B)
    observed: object = accepted.second
    assert isinstance(observed, StatementArtifact)

    def handler(invocation: dynamic.Invocation) -> Pair[Artifact]:
        validated.validate_pair(mixed, validated.expected_result(invocation))
        return mixed

    checked = dynamic.transformed_proxy(worker, handler)
    with pytest.raises(TypeError, match="violates selected arm"):
        checked.build(E, B)
    assert worker.calls == 0


def test_restriction() -> None:
    worker = Worker("A")
    narrow: BuildService = worker
    assert hasattr(narrow, "shutdown")
    assert not hasattr(RestrictedService(worker), "shutdown")
    assert not hasattr(dynamic.proxy(worker, lambda invocation: invocation.proceed()), "shutdown")


@pytest.mark.parametrize("factory", [GatedService, dynamic_gate])
def test_revocation(factory: Callable[[BuildService, Budget], BuildService]) -> None:
    worker, budget = Worker("A"), Budget(1)
    gate = factory(worker, budget)
    assert gate.build(E, B).worker == "A"
    with pytest.raises(PermissionError):
        gate.build(E, B)
    budget.revoke()
    with pytest.raises(PermissionError):
        gate.build(E, B)
    assert worker.calls == 1


def test_deferred_revocation() -> None:
    worker, budget = Worker("A"), Budget(2)
    op = CompileExpression(E, B)
    protected = defer(op, GatedService(worker, budget))
    budget.consume()
    admitted = defer(op, worker)
    budget.revoke()
    with pytest.raises(PermissionError):
        protected()
    assert admitted().worker == admitted().worker == "A"
    assert worker.calls == 2


def test_unsupported_job() -> None:
    worker = Worker("A")
    with pytest.raises(TypeError, match="unsupported job"):
        dispatch(object(), worker, B)
    with pytest.raises(AssertionError):
        worker.build(cast(Job, object()), B)


def test_matched_operation_workload() -> None:
    """Every operation runs once per receiver with the same data as P1–P3."""
    a, b = Worker("A"), Worker("B")
    e = replicate_operation(CompileExpression(E, B), a, b)
    s = replicate_operation(CompileStatement(S, B), a, b)
    m = replicate_operation(CompileModule(M, B), a, b)
    assert e == Pair(ExpressionArtifact("A", "LOCAL:1+2"), ExpressionArtifact("B", "LOCAL:1+2"))
    assert s == Pair(
        StatementArtifact("A", "LOCAL:return 1"), StatementArtifact("B", "LOCAL:return 1")
    )
    assert m == Pair(
        ModuleArtifact("A", "LOCAL:export main"), ModuleArtifact("B", "LOCAL:export main")
    )
    assert replicate_operation(Load(Key(e.first)), a, b) == Pair(e.first, e.first)
    assert a.calls == b.calls == 4


def test_validated_nested_proxies() -> None:
    """Declared argument binding still works when the target is itself mediated."""
    a, b = Worker("A"), Worker("B")
    log: list[str] = []
    outer = validated.replicate(dynamic.proxy(a, dynamic.audit(log.append)), b)
    result = outer.build(backend=B, job=E)
    assert result.first.worker == "A" and result.second.worker == "B"
    assert outer.load(key=Key(result.first)) == Pair(result.first, result.first)
    assert log == ["enter:build", "exit:build", "enter:load", "exit:load"]
    assert a.calls == b.calls == 2


def test_validated_invalid_arguments() -> None:
    """Reject bad arm inputs before either receiver runs."""
    a, b = Worker("A"), Worker("B")
    service = validated.replicate(a, b)
    with pytest.raises(TypeError, match="invalid backend"):
        service.build(E, cast(Backend, object()))
    with pytest.raises(TypeError, match="unsupported build arm"):
        service.build(cast(Job, object()), B)
    assert a.calls == b.calls == 0


def test_matched_callable_workload() -> None:
    """ParamSpec maps concrete callable signatures for all three arms and load."""
    a, b = Worker("A"), Worker("B")

    # Specialize the overloaded source method to each ordinary callable type.
    # The same generic mapper handles each without an erased boundary.
    def expression(service: BuildService) -> Callable[[Expression, Backend], ExpressionArtifact]:
        return service.build

    def statement(service: BuildService) -> Callable[[Statement, Backend], StatementArtifact]:
        return service.build

    def module(service: BuildService) -> Callable[[ModuleJob, Backend], ModuleArtifact]:
        return service.build

    e = replicate_callable(expression(a), expression(b))(E, B)
    s = replicate_callable(statement(a), statement(b))(S, B)
    m = replicate_callable(module(a), module(b))(M, B)
    assert e == Pair(ExpressionArtifact("A", "LOCAL:1+2"), ExpressionArtifact("B", "LOCAL:1+2"))
    assert s == Pair(
        StatementArtifact("A", "LOCAL:return 1"), StatementArtifact("B", "LOCAL:return 1")
    )
    assert m == Pair(
        ModuleArtifact("A", "LOCAL:export main"), ModuleArtifact("B", "LOCAL:export main")
    )

    def load(service: BuildService) -> Callable[[Key[ExpressionArtifact]], ExpressionArtifact]:
        return service.load

    assert replicate_callable(load(a), load(b))(Key(e.first)) == Pair(e.first, e.first)
    assert a.calls == b.calls == 4
