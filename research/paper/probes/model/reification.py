"""Exact runtime descriptor model for paper P13.

The bounded dispatch core currently represents TypeId and GenericId as strings.
This module provides a canonical structural descriptor layer that can map the
supported subset into those IDs without collapsing module identity or generic
arguments.

Richer reified calls may also carry witness evidence and lookup context. Because
the current ExactCall type has no fields for those discriminators,
to_bounded_exact_call() refuses such calls instead of silently dropping them.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

from dataclasses import dataclass
import json
from typing import Any

from .semantic import ExactCall


def _canonical_json(value: Any) -> str:
    return json.dumps(
        value,
        sort_keys=True,
        separators=(",", ":"),
        ensure_ascii=False,
    )


def _stable_id(prefix: str, value: Any) -> str:
    # Keep structural identity explicit rather than introducing a hash
    # collision assumption into the semantic model.
    return prefix + ":" + _canonical_json(value)


@dataclass(frozen=True)
class ExactTypeDescriptor:
    module: str
    nominal: str
    arguments: tuple["ExactTypeDescriptor", ...] = ()
    variant: str | None = None
    generated_identity: str | None = None

    def to_document(self) -> dict[str, Any]:
        return {
            "module": self.module,
            "nominal": self.nominal,
            "arguments": [
                argument.to_document()
                for argument in self.arguments
            ],
            "variant": self.variant,
            "generated_identity": self.generated_identity,
        }

    def canonical_type_id(self) -> str:
        return _stable_id("type", self.to_document())

    def nominal_only_key(self) -> str:
        """DELIBERATELY LOSSY comparator used by negative controls."""

        return self.nominal


@dataclass(frozen=True)
class GenericBinding:
    owner: str
    parameter: str
    value: ExactTypeDescriptor

    def to_document(self) -> dict[str, Any]:
        return {
            "owner": self.owner,
            "parameter": self.parameter,
            "value": self.value.to_document(),
        }


@dataclass(frozen=True)
class GenericEnvironment:
    bindings: tuple[GenericBinding, ...] = ()

    def to_document(self) -> list[dict[str, Any]]:
        return [
            binding.to_document()
            for binding in sorted(
                self.bindings,
                key=lambda item: (
                    item.owner,
                    item.parameter,
                    item.value.canonical_type_id(),
                ),
            )
        ]

    def canonical_generic_id(self) -> str | None:
        if not self.bindings:
            return None
        return _stable_id("generic-env", self.to_document())


@dataclass(frozen=True)
class EvidenceDescriptor:
    protocol_module: str
    protocol_name: str
    witness_type: ExactTypeDescriptor
    witness_identity: str

    def to_document(self) -> dict[str, Any]:
        return {
            "protocol_module": self.protocol_module,
            "protocol_name": self.protocol_name,
            "witness_type": self.witness_type.to_document(),
            "witness_identity": self.witness_identity,
        }


@dataclass(frozen=True)
class ReifiedCall:
    receiver: ExactTypeDescriptor
    selector: str
    arguments: tuple[ExactTypeDescriptor, ...]
    generic_environment: GenericEnvironment = GenericEnvironment()
    evidence: tuple[EvidenceDescriptor, ...] = ()
    lookup_context: str = "default"

    def to_document(self) -> dict[str, Any]:
        return {
            "receiver": self.receiver.to_document(),
            "selector": self.selector,
            "arguments": [
                argument.to_document()
                for argument in self.arguments
            ],
            "generic_environment": (
                self.generic_environment.to_document()
            ),
            "evidence": [
                item.to_document()
                for item in sorted(
                    self.evidence,
                    key=lambda witness: (
                        witness.protocol_module,
                        witness.protocol_name,
                        witness.witness_identity,
                    ),
                )
            ],
            "lookup_context": self.lookup_context,
        }

    def canonical_query_id(self) -> str:
        return _stable_id("reified-call", self.to_document())

    def nominal_only_key(self) -> tuple[str, str, tuple[str, ...]]:
        """DELIBERATELY LOSSY cache/dispatch key for negative controls."""

        return (
            self.receiver.nominal_only_key(),
            self.selector,
            tuple(
                argument.nominal_only_key()
                for argument in self.arguments
            ),
        )


class UnsupportedBoundedProjection(ValueError):
    pass


def to_bounded_exact_call(call: ReifiedCall) -> ExactCall:
    """Project the exact subset representable by the current Python core.

    Witness evidence and non-default lookup context are semantic discriminators
    that ExactCall cannot encode today. Dropping them would be unsound, so this
    projection refuses instead.
    """

    if call.evidence:
        raise UnsupportedBoundedProjection(
            "bounded ExactCall cannot represent witness evidence"
        )
    if call.lookup_context != "default":
        raise UnsupportedBoundedProjection(
            "bounded ExactCall cannot represent lookup context"
        )

    return ExactCall(
        receiver=call.receiver.canonical_type_id(),
        selector=call.selector,
        arguments=tuple(
            argument.canonical_type_id()
            for argument in call.arguments
        ),
        generic=call.generic_environment.canonical_generic_id(),
    )


def descriptor(
    module: str,
    nominal: str,
    *arguments: ExactTypeDescriptor,
    variant: str | None = None,
    generated_identity: str | None = None,
) -> ExactTypeDescriptor:
    return ExactTypeDescriptor(
        module=module,
        nominal=nominal,
        arguments=tuple(arguments),
        variant=variant,
        generated_identity=generated_identity,
    )
