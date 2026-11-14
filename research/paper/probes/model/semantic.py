"""Coq-aligned structural call model for the paper reference artifact.

This module deliberately sits beside :mod:`model.core` instead of replacing it.
The original metadata probes keep their stable API while this layer mirrors the
current formal development's distinction between structural exact calls and
their encoded lookup projection.

No production Telos representation is implied by the encoder below.  Structural
`ExactCall` values are the semantic authority; encoded keys are only immutable
lookup identities inside this research model.
"""

from __future__ import annotations

from dataclasses import dataclass
from itertools import product
from typing import TypeAlias

from .core import (
    DispatchKey,
    DispatchWorld,
    GenericId,
    Selection,
    Selector,
    TypeGraph,
    TypeId,
    select_minima,
)

EncodedCallKey: TypeAlias = str


@dataclass(frozen=True)
class ExactCall:
    receiver: TypeId
    selector: Selector
    arguments: tuple[TypeId, ...]
    generic: GenericId = None

    def dispatch_key(self) -> DispatchKey:
        return DispatchKey(
            self.receiver,
            self.selector,
            self.arguments,
            self.generic,
        )


def _encode_text(value: str) -> str:
    raw = value.encode("utf-8")
    return f"{len(raw)}:{raw.hex()}"


def _encode_optional_text(value: str | None) -> str:
    if value is None:
        return "n"
    return "s" + _encode_text(value)


def encode_exact_call(call: ExactCall) -> EncodedCallKey:
    """Return an injective length-delimited research key for one exact call."""

    arguments = "".join(_encode_text(argument) for argument in call.arguments)
    return (
        "r"
        + _encode_text(call.receiver)
        + "s"
        + _encode_text(call.selector)
        + f"a{len(call.arguments)}:"
        + arguments
        + "g"
        + _encode_optional_text(call.generic)
    )


def generate_call_domain(
    graph: TypeGraph,
    receiver_bound: TypeId,
    selector: Selector,
    argument_bounds: tuple[TypeId, ...],
    generic: GenericId,
) -> tuple[ExactCall, ...]:
    """Enumerate every exact runtime tuple admitted by the static bounds."""

    receivers = graph.runtime_subtypes(receiver_bound)
    argument_domains = tuple(
        graph.runtime_subtypes(bound) for bound in argument_bounds
    )
    if not receivers or any(not values for values in argument_domains):
        return ()
    return tuple(
        ExactCall(receiver, selector, tuple(arguments), generic)
        for receiver in receivers
        for arguments in product(*argument_domains)
    )


@dataclass(frozen=True)
class StructuralCallCert:
    cert_id: str
    receiver_bound: TypeId
    selector: Selector
    argument_bounds: tuple[TypeId, ...]
    generic: GenericId
    result_bound: TypeId
    exact_domain: tuple[ExactCall, ...]
    encoded_domain: tuple[EncodedCallKey, ...]

    @classmethod
    def emit(
        cls,
        graph: TypeGraph,
        *,
        cert_id: str,
        receiver_bound: TypeId,
        selector: Selector,
        argument_bounds: tuple[TypeId, ...],
        generic: GenericId,
        result_bound: TypeId,
    ) -> "StructuralCallCert":
        exact = generate_call_domain(
            graph,
            receiver_bound,
            selector,
            argument_bounds,
            generic,
        )
        return cls(
            cert_id=cert_id,
            receiver_bound=receiver_bound,
            selector=selector,
            argument_bounds=argument_bounds,
            generic=generic,
            result_bound=result_bound,
            exact_domain=exact,
            encoded_domain=tuple(encode_exact_call(call) for call in exact),
        )

    def expected_exact_domain(self, graph: TypeGraph) -> tuple[ExactCall, ...]:
        return generate_call_domain(
            graph,
            self.receiver_bound,
            self.selector,
            self.argument_bounds,
            self.generic,
        )

    def formation_errors(self, graph: TypeGraph) -> tuple[str, ...]:
        errors: list[str] = []
        expected_exact = self.expected_exact_domain(graph)
        if self.exact_domain != expected_exact:
            errors.append("CERT_EXACT_DOMAIN_MISMATCH")
        expected_encoded = tuple(encode_exact_call(call) for call in self.exact_domain)
        if self.encoded_domain != expected_encoded:
            errors.append("CERT_ENCODED_DOMAIN_MISMATCH")
        if len(set(self.exact_domain)) != len(self.exact_domain):
            errors.append("CERT_DUPLICATE_EXACT_CALL")
        if len(set(self.encoded_domain)) != len(self.encoded_domain):
            errors.append("CERT_ENCODED_KEY_COLLISION")
        return tuple(errors)

    def contains(self, call: ExactCall) -> bool:
        return call in self.exact_domain

    def contains_encoded(self, key: EncodedCallKey) -> bool:
        return key in self.encoded_domain


def call_within_certificate_bounds(
    graph: TypeGraph,
    call: ExactCall,
    cert: StructuralCallCert,
) -> bool:
    if call.selector != cert.selector or call.generic != cert.generic:
        return False
    if not graph.is_subtype(call.receiver, cert.receiver_bound):
        return False
    if len(call.arguments) != len(cert.argument_bounds):
        return False
    return all(
        graph.is_subtype(actual, bound)
        for actual, bound in zip(call.arguments, cert.argument_bounds)
    )


def select_exact_call(world: DispatchWorld, call: ExactCall) -> Selection:
    return select_minima(world, call.dispatch_key())
