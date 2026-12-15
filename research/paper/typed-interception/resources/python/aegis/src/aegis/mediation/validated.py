"""Explicit runtime reconstruction of the selected operation's result contract.

The registry is workload-specific metadata, not automatic reification of
Python's generic types. A load key carries a concrete value as its witness.
"""

from inspect import Signature, signature
from typing import cast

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
from aegis.mediation.dynamic import Invocation, Method, transformed_proxy
from aegis.services import BuildService, ReplicatedService, Worker

_BUILD_RESULTS: dict[type[object], type[Artifact]] = {
    Expression: ExpressionArtifact,
    Statement: StatementArtifact,
    ModuleJob: ModuleArtifact,
}


def _bound_signature(method: Method) -> Signature:
    """Remove self from the canonical service implementation signature."""
    contract = signature(method)
    return contract.replace(parameters=list(contract.parameters.values())[1:])


_SIGNATURES = {
    "build": _bound_signature(Worker.build),
    "load": _bound_signature(Worker.load),
}


def expected_result(invocation: Invocation) -> type[Artifact]:
    """Resolve the expected result class using normalized invocation arguments."""
    contract = _SIGNATURES.get(invocation.method_name)
    if contract is None:
        raise TypeError(f"unsupported method: {invocation.method_name}")
    arguments = invocation.bind(contract)
    if invocation.method_name == "build":
        if not isinstance(arguments["backend"], Backend):
            raise TypeError("invalid backend")
        result = _BUILD_RESULTS.get(type(arguments["job"]))
        if result is None:
            raise TypeError("unsupported build arm")
        return result
    if invocation.method_name == "load":
        key = arguments["key"]
        if isinstance(key, Key):
            # Generic arguments are erased at runtime. Observe the raw field
            # and validate its class instead of trusting the annotation.
            value = cast(object, getattr(cast(object, key), "value"))
            if isinstance(value, (ExpressionArtifact, StatementArtifact, ModuleArtifact)):
                return type(value)
        raise TypeError("invalid load key")
    raise TypeError(f"unsupported method: {invocation.method_name}")


def validate_pair(pair: Pair[object], expected: type[Artifact]) -> None:
    """Reject either component if it violates the selected result class."""
    if not isinstance(pair.first, expected) or not isinstance(pair.second, expected):
        raise TypeError(f"pair violates selected arm: {expected.__name__}")


def replicate(primary: BuildService, secondary: BuildService) -> ReplicatedService:
    """Validate against the selected arm before delivering the transformed pair."""

    def handler(invocation: Invocation) -> Pair[object]:
        expected = expected_result(invocation)
        pair = Pair(invocation.proceed(), invocation.forward(secondary))
        validate_pair(pair, expected)
        return pair

    return transformed_proxy(primary, handler)
