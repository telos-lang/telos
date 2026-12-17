"""Dynamic invocation and result transformation with one explicit typing escape.

The proxy models ordinary named service methods, not arbitrary Python special
methods or transparent object identity. The cast in the factory is a declared
trust boundary: it tells a checker about the intended surface but proves
nothing about the handler's behavior.
"""

from collections.abc import Callable
from dataclasses import dataclass
from inspect import Signature, signature
from typing import cast

from aegis.domain import Pair
from aegis.services import BuildService, ReplicatedService

type Handler = Callable[[Invocation], object]
type Method = Callable[..., object]


@dataclass(frozen=True, slots=True)
class Invocation:
    """Captured method, receiver and arguments, with repeatable forwarding."""

    method_name: str
    target: object
    args: tuple[object, ...]
    kwargs: dict[str, object]

    def forward(self, target: object) -> object:
        """Invoke the same named operation on a different receiver."""
        method = cast(Method, getattr(target, self.method_name))
        return method(*self.args, **self.kwargs)

    def proceed(self) -> object:
        """Invoke the captured receiver; the result is deliberately erased."""
        return self.forward(self.target)

    def bind(self, contract: Signature | None = None) -> dict[str, object]:
        """Normalize arguments using an explicit or receiver-derived signature.

        A declared signature avoids inspecting a nested proxy's generic wrapper.
        """
        if contract is None:
            method = cast(Method, getattr(self.target, self.method_name))
            contract = signature(method)
        bound = contract.bind(*self.args, **self.kwargs)
        bound.apply_defaults()
        return cast(dict[str, object], bound.arguments)


class DynamicProxy:
    """Mediate only an explicitly allowed set of named callable attributes."""

    def __init__(self, target: object, handler: Handler, allowed: frozenset[str]) -> None:
        self._target = target
        self._handler = handler
        self._allowed = allowed

    def __getattr__(self, name: str) -> Method:
        if name not in self._allowed:
            raise AttributeError(name)

        def invoke(*args: object, **kwargs: object) -> object:
            return self._handler(Invocation(name, self._target, args, kwargs))

        return invoke


_SERVICE_METHODS = frozenset({"build", "load"})


def proxy(target: BuildService, handler: Handler) -> BuildService:
    """Advertise the source protocol through an explicit unchecked boundary."""
    return cast(BuildService, DynamicProxy(target, handler, _SERVICE_METHODS))


def transformed_proxy(target: BuildService, handler: Handler) -> ReplicatedService:
    """Advertise the mapped protocol; this cast does not validate the handler."""
    return cast(ReplicatedService, DynamicProxy(target, handler, _SERVICE_METHODS))


def replicate(primary: BuildService, secondary: BuildService) -> ReplicatedService:
    """Transform every allowed operation without enumerating its signatures."""

    def handler(invocation: Invocation) -> Pair[object]:
        return Pair(invocation.proceed(), invocation.forward(secondary))

    return transformed_proxy(primary, handler)


def audit(log: Callable[[str], None]) -> Handler:
    """Create reusable advice recording entry and exceptional or normal exit."""

    def handler(invocation: Invocation) -> object:
        log(f"enter:{invocation.method_name}")
        try:
            return invocation.proceed()
        finally:
            log(f"exit:{invocation.method_name}")

    return handler
