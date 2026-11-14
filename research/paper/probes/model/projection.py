"""Semantic-to-resolved projection for the paper reference model.

The semantic world remains authoritative for arm selection. Projection is
relative to an explicit finite ExactCall domain and an independent binding
metadata table. A resolved row therefore records both the structural exact
call and the executable metadata selected for that call.
"""

from __future__ import annotations

from dataclasses import dataclass

from .core import DispatchWorld, GenericId, SelectionKind, TypeGraph, TypeId
from .decisions import Decision, ReasonCode
from .semantic import EncodedCallKey, ExactCall, encode_exact_call, select_exact_call


@dataclass(frozen=True)
class BindingMetadata:
    binding_id: str
    body_id: str
    body_digest: str
    inline_digest: str | None = None


@dataclass(frozen=True)
class ResolvedBinding:
    arm_id: str
    binding_id: str
    body_id: str
    body_digest: str
    inline_digest: str | None
    receiver_bound: TypeId
    argument_bounds: tuple[TypeId, ...]
    result: TypeId


@dataclass(frozen=True)
class ResolvedRow:
    key: EncodedCallKey
    exact_call: ExactCall
    binding: ResolvedBinding


@dataclass(frozen=True)
class ResolvedWorld:
    graph: TypeGraph
    rows: tuple[ResolvedRow, ...]
    generic_descriptors: tuple[GenericId, ...]
    world_id: str

    def __post_init__(self) -> None:
        keys = [row.key for row in self.rows]
        if len(set(keys)) != len(keys):
            raise ValueError("duplicate encoded call key in resolved world")
        calls = [row.exact_call for row in self.rows]
        if len(set(calls)) != len(calls):
            raise ValueError("duplicate structural exact call in resolved world")

    def resolve_key(self, key: EncodedCallKey) -> ResolvedBinding | None:
        matches = [row.binding for row in self.rows if row.key == key]
        return matches[0] if len(matches) == 1 else None

    def resolve_exact(self, call: ExactCall) -> ResolvedBinding | None:
        key = encode_exact_call(call)
        matches = [
            row.binding
            for row in self.rows
            if row.key == key and row.exact_call == call
        ]
        return matches[0] if len(matches) == 1 else None

    def row_for_exact(self, call: ExactCall) -> ResolvedRow | None:
        key = encode_exact_call(call)
        matches = [
            row
            for row in self.rows
            if row.key == key and row.exact_call == call
        ]
        return matches[0] if len(matches) == 1 else None


@dataclass(frozen=True)
class ProjectedWorld:
    semantic: DispatchWorld
    resolved: ResolvedWorld


@dataclass(frozen=True)
class ProjectionResult:
    decision: Decision
    world: ProjectedWorld | None = None


def _metadata_map(
    metadata: tuple[BindingMetadata, ...],
) -> tuple[Decision, dict[str, BindingMetadata]]:
    by_id: dict[str, BindingMetadata] = {}
    duplicates: list[str] = []
    for item in metadata:
        if item.binding_id in by_id:
            duplicates.append(item.binding_id)
        else:
            by_id[item.binding_id] = item
    if duplicates:
        return (
            Decision.reject(ReasonCode.PROJECTION_BINDING_METADATA_DUPLICATE),
            by_id,
        )
    return Decision.accept(), by_id


def project_world(
    semantic_world: DispatchWorld,
    metadata: tuple[BindingMetadata, ...],
    exact_calls: tuple[ExactCall, ...],
    *,
    resolved_world_id: str | None = None,
) -> ProjectionResult:
    """Project selected semantic arms for the supplied exact-call domain."""

    if not semantic_world.well_formed():
        return ProjectionResult(
            Decision.reject(ReasonCode.PROJECTION_WORLD_INVALID)
        )

    metadata_decision, by_binding = _metadata_map(metadata)
    if not metadata_decision.accepted:
        return ProjectionResult(metadata_decision)

    seen_calls: set[ExactCall] = set()
    seen_keys: set[EncodedCallKey] = set()
    rows: list[ResolvedRow] = []

    for call in exact_calls:
        if call in seen_calls:
            return ProjectionResult(
                Decision.reject(ReasonCode.PROJECTION_KEY_COLLISION)
            )
        seen_calls.add(call)

        key = encode_exact_call(call)
        if key in seen_keys:
            return ProjectionResult(
                Decision.reject(ReasonCode.PROJECTION_KEY_COLLISION)
            )
        seen_keys.add(key)

        selection = select_exact_call(semantic_world, call)
        if selection.kind is SelectionKind.MISS:
            return ProjectionResult(
                Decision.reject(ReasonCode.PROJECTION_MISS)
            )
        if selection.kind is SelectionKind.AMBIGUOUS:
            return ProjectionResult(
                Decision.reject(ReasonCode.PROJECTION_AMBIGUOUS)
            )
        if selection.kind is SelectionKind.UNKNOWN:
            return ProjectionResult(
                Decision.unknown(ReasonCode.PROJECTION_UNKNOWN)
            )
        if selection.arm is None:
            return ProjectionResult(
                Decision.reject(ReasonCode.PROJECTION_MISS)
            )

        arm = selection.arm
        binding_metadata = by_binding.get(arm.binding_id)
        if binding_metadata is None:
            return ProjectionResult(
                Decision.reject(
                    ReasonCode.PROJECTION_BINDING_METADATA_MISSING
                )
            )

        rows.append(
            ResolvedRow(
                key=key,
                exact_call=call,
                binding=ResolvedBinding(
                    arm_id=arm.arm_id,
                    binding_id=arm.binding_id,
                    body_id=binding_metadata.body_id,
                    body_digest=binding_metadata.body_digest,
                    inline_digest=binding_metadata.inline_digest,
                    receiver_bound=call.receiver,
                    argument_bounds=arm.parameters,
                    result=arm.result,
                ),
            )
        )

    resolved = ResolvedWorld(
        graph=semantic_world.graph,
        rows=tuple(rows),
        generic_descriptors=semantic_world.generic_descriptors,
        world_id=resolved_world_id or semantic_world.world_id,
    )
    return ProjectionResult(
        Decision.accept(),
        ProjectedWorld(semantic=semantic_world, resolved=resolved),
    )
