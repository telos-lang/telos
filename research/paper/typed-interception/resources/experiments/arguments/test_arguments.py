"""Matched runtime and exact static contracts for nonidentity argument lowering."""

from typing import assert_type

import pytest
from aegis.argument_mapping import (
    EXPRESSION,
    ExpressionText,
    Gateway,
    Lowered,
    ModuleManifest,
    Request,
    Route,
    StatementText,
    Ticket,
    TypedGateway,
    adapt,
    backend,
    dynamic,
    expression_callable,
    lower_expression,
    lower_module,
    lower_ticket,
    source_expression,
    transform,
)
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
from aegis.services import BuildService, Worker


def factory(a: BuildService, b: BuildService, mode: str) -> Gateway:
    """Choose one of the matched gateway implementations."""
    if mode == "typed":
        return TypedGateway(a, b)
    return dynamic(a, b, checked=mode == "checked")


def broad(gateway: Gateway, request: Request) -> CorrelatedPair:
    """Require a precise mapped union for a broadly typed exposed request."""
    return assert_type(gateway.build(request), CorrelatedPair)


@pytest.mark.parametrize("mode", ["typed", "dynamic", "checked"])
def test_matched_gateway(mode: str) -> None:
    a, b = Worker("A"), Worker("B")
    service = factory(a, b, mode)
    e = assert_type(service.build(ExpressionText("  x "), "edge"), Pair[ExpressionArtifact])
    s = assert_type(
        service.build(endpoint="cloud", request=StatementText(" return x ")),
        Pair[StatementArtifact],
    )
    m = assert_type(service.build(ModuleManifest(" app ", " main ")), Pair[ModuleArtifact])
    assert e == Pair(ExpressionArtifact("A", "LOCAL:x"), ExpressionArtifact("B", "LOCAL:x"))
    assert s == Pair(
        StatementArtifact("A", "REMOTE:return x"), StatementArtifact("B", "REMOTE:return x")
    )
    assert m == Pair(ModuleArtifact("A", "LOCAL:app:main"), ModuleArtifact("B", "LOCAL:app:main"))
    assert assert_type(
        service.load(ticket=Ticket("read", Key(e.first))), Pair[ExpressionArtifact]
    ) == Pair(e.first, e.first)
    assert assert_type(service.load(Ticket("read", Key(s.first))), Pair[StatementArtifact]) == Pair(
        s.first, s.first
    )
    with pytest.raises(ValueError, match="empty source"):
        service.build(ExpressionText(" "))
    with pytest.raises(ValueError, match="unknown endpoint"):
        service.build(ExpressionText("x"), "bad")
    with pytest.raises(ValueError, match="invalid ticket scope"):
        service.load(Ticket("write", Key(e.first)))
    assert a.calls == b.calls == 5
    assert broad(service, ExpressionText("x")) == e


def test_lower_once() -> None:
    a, b = Worker("A"), Worker("B")
    count = 0

    def lower(request: ExpressionText) -> Expression:
        nonlocal count
        count += 1
        return EXPRESSION.lower(request)

    route = Route(lower, source_expression)
    assert (
        assert_type(
            transform(route, ExpressionText(" x "), "edge", a, b), Pair[ExpressionArtifact]
        ).first.source
        == "LOCAL:x"
    )
    assert count == a.calls == b.calls == 1


def test_dynamic_wrong_lowering() -> None:
    a, b = Worker("A"), Worker("B")

    def wrong(request: object) -> Job:
        return Statement("wrong")

    unchecked = dynamic(a, b, lower=wrong, checked=False)
    observed: object = unchecked.build(ExpressionText("x")).first
    assert isinstance(observed, StatementArtifact)
    assert a.calls == b.calls == 1
    checked = dynamic(a, b, lower=wrong, checked=True)
    with pytest.raises(TypeError, match="wrong lowered argument"):
        checked.build(ExpressionText("x"))
    assert a.calls == b.calls == 1


def test_dynamic_wrong_result() -> None:
    a, b = Worker("A"), Worker("B")

    def mixed(first: Artifact, second: Artifact) -> Pair[Artifact]:
        return Pair(first, StatementArtifact("B", "wrong"))

    checked = dynamic(a, b, combine=mixed, checked=True)
    with pytest.raises(TypeError, match="wrong mapped result"):
        checked.build(ExpressionText("x"))
    assert a.calls == b.calls == 1
    with pytest.raises(TypeError, match="wrong mapped result"):
        checked.load(Ticket("read", Key(ExpressionArtifact("A", "x"))))
    assert a.calls == b.calls == 2


def test_paramspec_shape_change() -> None:
    a, b = Worker("A"), Worker("B")
    count = 0

    def lower(name: str, /, *, entry: str, endpoint: str = "edge") -> Lowered[ModuleJob]:
        nonlocal count
        count += 1
        return Lowered(lower_module(ModuleManifest(name, entry)), backend(endpoint))

    def first(args: Lowered[ModuleJob]) -> ModuleArtifact:
        return a.build(args.job, args.target)

    def second(args: Lowered[ModuleJob]) -> ModuleArtifact:
        return b.build(args.job, args.target)

    mapped = adapt(lower, first, second)
    result = assert_type(mapped(" app ", entry=" main "), Pair[ModuleArtifact])
    assert result == Pair(
        ModuleArtifact("A", "LOCAL:app:main"), ModuleArtifact("B", "LOCAL:app:main")
    )
    assert count == a.calls == b.calls == 1
    assert mapped("app", entry="main", endpoint="cloud").first.source == "REMOTE:app:main"
    assert count == a.calls == b.calls == 2


def test_typed_callable_and_generic_load() -> None:
    a, b = Worker("A"), Worker("B")
    e = assert_type(
        expression_callable(a, b)(ExpressionText(" x "), "edge"), Pair[ExpressionArtifact]
    )
    assert e.first == ExpressionArtifact("A", "LOCAL:x")

    def first(key: Key[ExpressionArtifact]) -> ExpressionArtifact:
        return a.load(key)

    def second(key: Key[ExpressionArtifact]) -> ExpressionArtifact:
        return b.load(key)

    def lower(ticket: Ticket[ExpressionArtifact]) -> Key[ExpressionArtifact]:
        return lower_ticket(ticket)

    mapped = adapt(lower, first, second)
    assert assert_type(mapped(Ticket("read", Key(e.first))), Pair[ExpressionArtifact]) == Pair(
        e.first, e.first
    )
    assert a.calls == b.calls == 2


def test_source_shape_is_distinct() -> None:
    """The exposed argument itself is not an ordinary source job."""
    assert not isinstance(ExpressionText("x"), (Expression, Statement, ModuleJob))
    assert lower_expression(ExpressionText(" x ")) == Expression("x")
    assert backend("edge") is Backend.LOCAL
