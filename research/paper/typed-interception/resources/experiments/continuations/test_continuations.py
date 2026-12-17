"""Runtime and exact static witnesses for retained and forwarded invocations."""

from typing import assert_type

import pytest
from aegis.argument_mapping import EXPRESSION, ExpressionText, Route, Ticket, source_expression
from aegis.capabilities import Budget, GatedService
from aegis.continuations import (
    BuildArgs,
    Envelope,
    Published,
    Retained,
    ScheduleArgs,
    ScheduleCapture,
    World,
    capture,
    capture_load,
    capture_selected,
    publish,
)
from aegis.domain import Backend, Expression, ExpressionArtifact, Key, Pair
from aegis.scheduling_core import (
    COMPLETE,
    WITHOUT_INTERSECTION,
    AcceleratedPlan,
    Accelerator,
    ArmWorker,
    IntersectionPlan,
    Job,
    Plan,
    Target,
    VectorJob,
    VectorPlan,
)
from aegis.scheduling_portable import GENERAL, INTERSECTION
from aegis.services import BuildService, Worker


def test_capture_replay_replace_forward_and_nested() -> None:
    a, b, c = Worker("A"), Worker("B"), Worker("C")
    lowerings = 0

    def lower(request: ExpressionText) -> Expression:
        nonlocal lowerings
        lowerings += 1
        return EXPRESSION.lower(request)

    route = Route(lower, source_expression)
    retained = assert_type(
        capture(route, ExpressionText(" x "), "edge", a),
        Retained[BuildService, BuildArgs[Expression], ExpressionArtifact],
    )
    assert lowerings == 1 and a.calls == 0
    expected = ExpressionArtifact("A", "LOCAL:x")
    assert retained.proceed() == retained.proceed() == expected
    assert retained.forward(b) == ExpressionArtifact("B", "LOCAL:x")

    replacement = retained.with_arguments(BuildArgs(Expression("y"), Backend.REMOTE))
    assert replacement.proceed() == ExpressionArtifact("A", "REMOTE:y")
    nested = replacement.replicate(b).map(Envelope)
    result = assert_type(nested.forward(c), Envelope[Pair[ExpressionArtifact]])
    assert result.value == Pair(
        ExpressionArtifact("C", "REMOTE:y"), ExpressionArtifact("B", "REMOTE:y")
    )
    assert nested.proceed().value.first.worker == "A"
    assert retained.proceed().source == "LOCAL:x"
    assert (lowerings, a.calls, b.calls, c.calls) == (1, 5, 3, 1)


def test_generic_ticket_capture_and_replace() -> None:
    a, b, c = Worker("A"), Worker("B"), Worker("C")
    key = Key(ExpressionArtifact("A", "stored"))
    retained = assert_type(
        capture_load(Ticket("read", key), a),
        Retained[BuildService, Key[ExpressionArtifact], ExpressionArtifact],
    )
    assert retained.replicate(b).proceed() == Pair(key.value, key.value)
    replacement = Key(ExpressionArtifact("C", "new"))
    assert retained.with_arguments(replacement).forward(c) == replacement.value
    with pytest.raises(ValueError, match="invalid ticket scope"):
        capture_load(Ticket("write", key), a)
    assert a.calls == b.calls == c.calls == 1


def test_authority_capture_and_forwarding() -> None:
    a, b = Worker("A"), Worker("B")
    budget = Budget(2)
    gate = GatedService(a, budget)
    retained = capture(EXPRESSION, ExpressionText("x"), "edge", gate)
    assert retained.proceed().worker == "A"
    budget.consume()
    admitted = capture(EXPRESSION, ExpressionText("x"), "edge", a)
    budget.revoke()
    with pytest.raises(PermissionError):
        retained.proceed()
    with pytest.raises(PermissionError):
        retained.with_arguments(BuildArgs(Expression("y"), Backend.LOCAL)).proceed()
    with pytest.raises(PermissionError):
        retained.forward(gate)
    assert retained.forward(b).worker == "B"
    assert admitted.proceed().worker == admitted.proceed().worker == "A"
    assert a.calls == 3 and b.calls == 1


def test_replication_failure_and_mapping_failure() -> None:
    a, b = Worker("A"), Worker("B")
    trace: list[str] = []
    retained = capture(EXPRESSION, ExpressionText("x"), "edge", a)
    b.shutdown()

    def envelope(pair: Pair[ExpressionArtifact]) -> Envelope[Pair[ExpressionArtifact]]:
        trace.append("mapped")
        return Envelope(pair)

    nested = retained.replicate(b).map(envelope)
    with pytest.raises(RuntimeError, match="worker stopped"):
        nested.proceed()
    assert a.calls == 1 and b.calls == 0 and not trace

    def failed_map(value: ExpressionArtifact) -> Envelope[ExpressionArtifact]:
        trace.append("failed map")
        raise ValueError("mapping failed")

    with pytest.raises(ValueError, match="mapping failed"):
        retained.map(failed_map).proceed()
    assert a.calls == 2 and trace == ["failed map"]
    a.shutdown()
    with pytest.raises(RuntimeError, match="worker stopped"):
        nested.proceed()
    assert a.calls == 2 and b.calls == 0 and trace == ["failed map"]


def test_world_replay_and_compatible_reselection() -> None:
    a, b = ArmWorker("A"), ArmWorker("B")
    initial = World(1, (publish(GENERAL.descriptor()),))
    current = World(2, tuple(publish(arm) for arm in COMPLETE))
    args: ScheduleArgs[Job, Target] = ScheduleArgs(VectorJob(), Accelerator())
    assert initial.resolve(args.job, args.target).arm == GENERAL.descriptor()
    broad = ScheduleCapture(GENERAL, a, args)
    assert type(assert_type(broad.replay(), Plan)) is Plan
    assert type(assert_type(broad.live(current, b), Plan)) is IntersectionPlan
    assert type(broad.replay()) is Plan
    assert a.calls == 2 and b.calls == 1

    exact = ScheduleCapture(INTERSECTION, a, ScheduleArgs(VectorJob(), Accelerator()))
    assert assert_type(exact.live(current, b), IntersectionPlan) == IntersectionPlan("B")
    with pytest.raises(ValueError, match="incompatible live result contract"):
        exact.live(initial, b)
    ambiguous = World(3, tuple(publish(arm) for arm in WITHOUT_INTERSECTION))
    with pytest.raises(ValueError, match="ambiguous arms"):
        exact.live(ambiguous, b)
    assert a.calls == 2 and b.calls == 2
    assert exact.replay() == IntersectionPlan("A")

    def revised(worker: ArmWorker, job: Job, target: Target) -> Plan:
        value = worker.invoke_selected(INTERSECTION.descriptor(), job, target)
        return IntersectionPlan(value.worker + "-v2")

    updated = World(
        4,
        tuple(publish(arm) for arm in WITHOUT_INTERSECTION)
        + (Published(INTERSECTION.descriptor(), revised),),
    )
    assert exact.live(updated, b) == IntersectionPlan("B-v2")
    assert exact.replay() == IntersectionPlan("A")
    assert a.calls == 4 and b.calls == 3

    runtime_capture = capture_selected(updated, a, args.job, args.target)
    assert runtime_capture.replay() == IntersectionPlan("A-v2")
    assert runtime_capture.live(current, b) == IntersectionPlan("B")
    assert runtime_capture.replay() == IntersectionPlan("A-v2")
    assert a.calls == 6 and b.calls == 4


def test_live_invalid_body_rejected_after_effect() -> None:
    a, b = ArmWorker("A"), ArmWorker("B")
    exact = ScheduleCapture(INTERSECTION, a, ScheduleArgs(VectorJob(), Accelerator()))

    def wrong(worker: ArmWorker, job: Job, target: Target) -> Plan:
        return worker.execute(VectorPlan)

    updated = World(5, (Published(INTERSECTION.descriptor(), wrong),))
    with pytest.raises(TypeError, match="violates published result contract"):
        exact.live(updated, b)
    assert a.calls == 0 and b.calls == 1


def test_deferred_argument_adaptation() -> None:
    """An outer argument mapping runs once per replay, before both receivers."""
    a, b = Worker("A"), Worker("B")
    base = capture(EXPRESSION, ExpressionText("x"), "edge", a)
    lowerings = 0

    def lower(request: ExpressionText) -> BuildArgs[Expression]:
        nonlocal lowerings
        lowerings += 1
        return BuildArgs(EXPRESSION.lower(request), Backend.REMOTE)

    nested = base.replicate(b).adapt_arguments(ExpressionText(" z "), lower).map(Envelope)
    assert lowerings == a.calls == b.calls == 0
    result = assert_type(
        nested.with_arguments(ExpressionText(" y ")).proceed(), Envelope[Pair[ExpressionArtifact]]
    )
    assert result.value == Pair(
        ExpressionArtifact("A", "REMOTE:y"), ExpressionArtifact("B", "REMOTE:y")
    )
    assert lowerings == a.calls == b.calls == 1
    with pytest.raises(ValueError, match="empty source"):
        nested.with_arguments(ExpressionText(" ")).proceed()
    assert lowerings == 2 and a.calls == b.calls == 1


def test_replacement_changes_live_applicability() -> None:
    """Replacing broad arguments changes the live arm, not the retained replay arm."""
    a, b = ArmWorker("A"), ArmWorker("B")
    world = World(1, tuple(publish(arm) for arm in COMPLETE))
    args: ScheduleArgs[Job, Target] = ScheduleArgs(VectorJob(), Accelerator())
    captured = ScheduleCapture(GENERAL, a, args)
    assert type(captured.live(world, b)) is IntersectionPlan
    replaced = captured.with_arguments(ScheduleArgs(Job(), Accelerator()))
    assert type(replaced.replay()) is Plan
    assert type(replaced.live(world, b)) is AcceleratedPlan
    assert type(captured.live(world, b)) is IntersectionPlan
    assert a.calls == 1 and b.calls == 3
