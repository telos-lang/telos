"""Nonidentity argument lowering and result mapping over the Aegis build service.

The exposed request types do not belong to the source job family. Endpoint
strings become backend tags, and a generic ticket is reduced to its typed key.
The typed alternatives preserve all three indices; the dynamic alternative
explicitly reconstructs the selected exposed contract.
"""

from collections.abc import Callable
from dataclasses import dataclass
from inspect import signature
from typing import Protocol, assert_never, cast, final, overload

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
from aegis.mediation.dynamic import DynamicProxy, Invocation
from aegis.services import BuildService


@final
@dataclass(frozen=True, slots=True)
class ExpressionText:
    """Exposed expression request; not a source Expression."""

    text: str


@final
@dataclass(frozen=True, slots=True)
class StatementText:
    """Exposed statement request; not a source Statement."""

    text: str


@final
@dataclass(frozen=True, slots=True)
class ModuleManifest:
    """Two exposed fields become one source module string."""

    name: str
    entry: str


@final
@dataclass(frozen=True, slots=True)
class Ticket[T: Artifact]:
    """Scoped envelope for a typed source key."""

    scope: str
    key: Key[T]


type Request = ExpressionText | StatementText | ModuleManifest


class Gateway(Protocol):
    """Mapped surface: each exposed request has its own replicated result."""

    @overload
    def build(
        self, request: ExpressionText, endpoint: str = "edge"
    ) -> Pair[ExpressionArtifact]: ...
    @overload
    def build(self, request: StatementText, endpoint: str = "edge") -> Pair[StatementArtifact]: ...
    @overload
    def build(self, request: ModuleManifest, endpoint: str = "edge") -> Pair[ModuleArtifact]: ...

    def build(self, request: Request, endpoint: str = "edge") -> CorrelatedPair:
        """Build using the exposed request and endpoint representation."""
        ...

    def load[T: Artifact](self, ticket: Ticket[T]) -> Pair[T]:
        """Lower a scoped ticket to a key, preserving the result index."""
        ...


def normalize(text: str) -> str:
    """Normalize whitespace and reject an empty source before invocation."""
    normalized = text.strip()
    if not normalized:
        raise ValueError("empty source")
    return normalized


def backend(endpoint: str) -> Backend:
    """Lower the exposed endpoint name to the source backend tag."""
    if endpoint == "edge":
        return Backend.LOCAL
    if endpoint == "cloud":
        return Backend.REMOTE
    raise ValueError("unknown endpoint")


def lower_expression(request: ExpressionText) -> Expression:
    """Lower only the expression arm's exposed request."""
    return Expression(normalize(request.text))


def lower_statement(request: StatementText) -> Statement:
    """Lower only the statement arm's exposed request."""
    return Statement(normalize(request.text))


def lower_module(request: ModuleManifest) -> ModuleJob:
    """Combine two manifest fields into a source module job."""
    return ModuleJob(f"{normalize(request.name)}:{normalize(request.entry)}")


def lower_ticket[T: Artifact](ticket: Ticket[T]) -> Key[T]:
    """Authorize the synthetic read scope and preserve the key's type."""
    if ticket.scope != "read":
        raise ValueError("invalid ticket scope")
    return ticket.key


@dataclass(frozen=True, slots=True)
class Route[E, J: Job, R: Artifact]:
    """Explicit exposed/source/result indices, carried through generic mediation."""

    lower: Callable[[E], J]
    source: Callable[[BuildService, J, Backend], R]


def source_expression(
    service: BuildService, job: Expression, target: Backend
) -> ExpressionArtifact:
    """Invoke the source expression overload."""
    return service.build(job, target)


def source_statement(service: BuildService, job: Statement, target: Backend) -> StatementArtifact:
    """Invoke the source statement overload."""
    return service.build(job, target)


def source_module(service: BuildService, job: ModuleJob, target: Backend) -> ModuleArtifact:
    """Invoke the source module overload."""
    return service.build(job, target)


EXPRESSION = Route(lower_expression, source_expression)
STATEMENT = Route(lower_statement, source_statement)
MODULE = Route(lower_module, source_module)


def transform[E, J: Job, R: Artifact](
    route: Route[E, J, R], request: E, endpoint: str, first: BuildService, second: BuildService
) -> Pair[R]:
    """Lower once and forward the same typed source arguments to both receivers."""
    target = backend(endpoint)
    job = route.lower(request)
    return Pair(route.source(first, job, target), route.source(second, job, target))


class TypedGateway:
    """Handwritten mapped surface; shared typed lowering/replication algorithm."""

    def __init__(self, first: BuildService, second: BuildService) -> None:
        self._first = first
        self._second = second

    @overload
    def build(
        self, request: ExpressionText, endpoint: str = "edge"
    ) -> Pair[ExpressionArtifact]: ...
    @overload
    def build(self, request: StatementText, endpoint: str = "edge") -> Pair[StatementArtifact]: ...
    @overload
    def build(self, request: ModuleManifest, endpoint: str = "edge") -> Pair[ModuleArtifact]: ...

    def build(self, request: Request, endpoint: str = "edge") -> CorrelatedPair:
        """Select the exposed arm before applying its typed route."""
        match request:
            case ExpressionText():
                return transform(EXPRESSION, request, endpoint, self._first, self._second)
            case StatementText():
                return transform(STATEMENT, request, endpoint, self._first, self._second)
            case ModuleManifest():
                return transform(MODULE, request, endpoint, self._first, self._second)
            case _:
                assert_never(request)

    def load[T: Artifact](self, ticket: Ticket[T]) -> Pair[T]:
        """Lower the generic ticket only once, then replicate retrieval."""
        key = lower_ticket(ticket)
        return Pair(self._first.load(key), self._second.load(key))


def adapt[**P, A, R](
    lower: Callable[P, A], first: Callable[[A], R], second: Callable[[A], R]
) -> Callable[P, Pair[R]]:
    """Map an arbitrary exposed parameter list to a typed source argument pack.

    ParamSpec preserves the lowering callable's positional, keyword and default
    parameter shape. The intermediate A links both source computations to the
    lowering result; R links both executions to the returned pair.
    """

    def mapped(*args: P.args, **kwargs: P.kwargs) -> Pair[R]:
        lowered = lower(*args, **kwargs)
        return Pair(first(lowered), second(lowered))

    return mapped


@dataclass(frozen=True, slots=True)
class Lowered[J: Job]:
    """Source argument pack: job plus backend."""

    job: J
    target: Backend


def expression_callable(
    first: BuildService, second: BuildService
) -> Callable[[ExpressionText, str], Pair[ExpressionArtifact]]:
    """An ordinary callable facade backed by a nonidentity typed adapter."""

    def lower(request: ExpressionText, endpoint: str) -> Lowered[Expression]:
        return Lowered(lower_expression(request), backend(endpoint))

    def primary(args: Lowered[Expression]) -> ExpressionArtifact:
        return first.build(args.job, args.target)

    def secondary(args: Lowered[Expression]) -> ExpressionArtifact:
        return second.build(args.job, args.target)

    return adapt(lower, primary, secondary)


# Dynamic baseline: explicit metadata connects exposed requests to source contracts.
_CONTRACTS: dict[type[object], tuple[type[Job], type[Artifact]]] = {
    ExpressionText: (Expression, ExpressionArtifact),
    StatementText: (Statement, StatementArtifact),
    ModuleManifest: (ModuleJob, ModuleArtifact),
}


def lower_dynamic(request: object) -> Job:
    """Erase the lowering result to the common job union."""
    if isinstance(request, ExpressionText):
        return lower_expression(request)
    if isinstance(request, StatementText):
        return lower_statement(request)
    if isinstance(request, ModuleManifest):
        return lower_module(request)
    raise ValueError("unsupported exposed arm")


def combine_pair(first: Artifact, second: Artifact) -> Pair[Artifact]:
    """Default erased result transformation."""
    return Pair(first, second)


def _build_shape(request: object, endpoint: str = "edge") -> None:
    """Canonical exposed signature for positional and keyword normalization."""


def _load_shape(ticket: object) -> None:
    """Canonical generic retrieval signature."""


def validate_pair(result: Pair[object], expected: type[Artifact]) -> None:
    """Validate both mapped components against the selected exposed contract."""
    if not isinstance(result.first, expected) or not isinstance(result.second, expected):
        raise TypeError("wrong mapped result")


def dynamic(
    first: BuildService,
    second: BuildService,
    lower: Callable[[object], Job] = lower_dynamic,
    combine: Callable[[Artifact, Artifact], Pair[object]] = combine_pair,
    *,
    checked: bool,
) -> Gateway:
    """Dynamic proxy with an explicit unchecked protocol assertion.

    The optional checker validates lowering before forwarding and the pair
    before delivery. The key value is a fixture-specific runtime type witness.
    """

    def handler(invocation: Invocation) -> Pair[object]:
        if invocation.method_name == "load":
            arguments = invocation.bind(signature(_load_shape))
            ticket = arguments["ticket"]
            if not isinstance(ticket, Ticket):
                raise TypeError("invalid ticket")
            # Inspect the erased envelope at the explicitly dynamic boundary.
            raw = cast(object, ticket)
            if getattr(raw, "scope") != "read":
                raise ValueError("invalid ticket scope")
            key = cast(object, getattr(raw, "key"))
            if not isinstance(key, Key):
                raise TypeError("invalid key")
            value = cast(object, getattr(cast(object, key), "value"))
            if not isinstance(value, (ExpressionArtifact, StatementArtifact, ModuleArtifact)):
                raise TypeError("invalid key value")
            # Reconstruct a typed key only after validating its payload.
            typed_key = Key(value)
            result = combine(first.load(typed_key), second.load(typed_key))
            if checked:
                validate_pair(result, type(value))
            return result

        arguments = invocation.bind(signature(_build_shape))
        request = arguments["request"]
        endpoint = arguments["endpoint"]
        contract = _CONTRACTS.get(type(request))
        if contract is None:
            raise ValueError("unsupported exposed arm")
        if not isinstance(endpoint, str):
            raise TypeError("invalid endpoint")
        target = backend(endpoint)
        job = lower(request)
        if checked and not isinstance(job, contract[0]):
            raise TypeError("wrong lowered argument")
        result = combine(first.build(job, target), second.build(job, target))
        if checked:
            validate_pair(result, contract[1])
        return result

    return cast(Gateway, DynamicProxy(first, handler, frozenset({"build", "load"})))
