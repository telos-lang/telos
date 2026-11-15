"""Production-structure correspondence model for typed interception.

This module mirrors the concrete shapes currently present on the Telos next
branch: RuntimeCallKey, InterceptionCall, and handler delivery result checking.
It is not the VM implementation and does not infer facts the production source
does not expose.

Snapshot authority:
  * site/arm key construction follows telos-core/src/vm/interception.rs;
  * key shape follows telos-core/src/typing/overlay.rs;
  * caller result comes from the closed Message<A,R> site contract;
  * selected Arm result is InterceptionCall.result_type.

Mapped/Rekey correspondence is deliberately optional. The audited runtime type
instantiator reduces Call<S> projections on RuntimeCallKey but no concrete
runtime Rekey reduction was identified in the audited slice. A mapped handler
therefore cannot be promoted by this bridge without an independent rekey
result witness.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal

from .core import TypeGraph, TypeId


PackKind = Literal["caller", "lanes"]
HandlerMode = Literal["ordinary", "mapped"]


@dataclass(frozen=True)
class RuntimeCallKeySnapshot:
    surface: TypeId
    selector: str
    generics: tuple[TypeId, ...]
    pack_kind: PackKind
    pack: tuple[TypeId, ...] | TypeId
    result: TypeId
    intercepted: bool


@dataclass(frozen=True)
class InterceptionCallSnapshot:
    surface: TypeId
    selector: str
    type_arguments: tuple[TypeId, ...]
    selected_arm_id: str
    selected_arm_result: TypeId
    result_type: TypeId
    caller_message_result: TypeId
    site_key: RuntimeCallKeySnapshot
    arm_key: RuntimeCallKeySnapshot


@dataclass(frozen=True)
class HandlerDeliverySnapshot:
    mode: HandlerMode
    expected_result: TypeId
    rekey_result_witness: TypeId | None = None
    # Mirrors resolved.instantiated.result_type before deliver_interception's
    # current unwrap_or(call.result_type) fallback.
    resolved_result_type: TypeId | None = None


@dataclass(frozen=True)
class ProductionCorrespondence:
    ordinary_ok: bool
    mapped_ok: bool
    reasons: tuple[str, ...]
    observations: tuple[str, ...] = ()

    @property
    def source_arm_correspondence_ok(self) -> bool:
        return self.ordinary_ok


def _known(graph: TypeGraph, *types: TypeId) -> bool:
    return all(type_id in graph.types for type_id in types)


def analyze_production_correspondence(
    graph: TypeGraph,
    call: InterceptionCallSnapshot,
    handler: HandlerDeliverySnapshot,
) -> ProductionCorrespondence:
    """Validate the finite decoding of one production interception capture."""

    reasons: list[str] = []
    observations: list[str] = []
    site = call.site_key
    arm = call.arm_key

    if not _known(
        graph,
        call.surface,
        call.selected_arm_result,
        call.result_type,
        call.caller_message_result,
        site.surface,
        site.result,
        arm.surface,
        arm.result,
        handler.expected_result,
    ):
        reasons.append("PROD_UNKNOWN_TYPE")

    for name, key in (("SITE", site), ("ARM", arm)):
        if key.surface != call.surface:
            reasons.append(f"PROD_{name}_SURFACE_MISMATCH")
        if key.selector != call.selector:
            reasons.append(f"PROD_{name}_SELECTOR_MISMATCH")
        if key.generics != call.type_arguments:
            reasons.append(f"PROD_{name}_GENERICS_MISMATCH")

    if site.pack_kind != "caller":
        reasons.append("PROD_SITE_PACK_NOT_CALLER")
    # Audited production behavior at 149746fc: capture_intercepted_call builds
    # both Site and Arm with RuntimeCallKeyPack::Caller. The Arm still contains
    # the selected-arm Pack node, but it does not use the overlay enum's
    # documented Lanes variant. This is representation drift, not a soundness
    # failure by itself; using Caller is what currently lets Arm::Arguments
    # reduce through call_key_projection.
    if arm.pack_kind != "caller":
        reasons.append("PROD_ARM_PACK_NOT_CURRENT_GROUND_REPRESENTATION")
    else:
        observations.append(
            "PROD_ARM_PACK_USES_CALLER_VARIANT_FOR_SELECTED_ARM"
        )
    if site.intercepted:
        reasons.append("PROD_SITE_SPURIOUSLY_INTERCEPTED")
    if not arm.intercepted:
        reasons.append("PROD_ARM_NOT_INTERCEPTED")

    if site.result != call.caller_message_result:
        reasons.append("PROD_SITE_RESULT_NOT_CALLER_MESSAGE_RESULT")

    if call.result_type != call.selected_arm_result:
        reasons.append("PROD_SELECTED_ARM_RESULT_DRIFT")
    if arm.result != call.result_type:
        reasons.append("PROD_ARM_KEY_RESULT_DRIFT")

    if _known(graph, arm.result, site.result) and not graph.is_subtype(
        arm.result,
        site.result,
    ):
        reasons.append("PROD_ARM_RESULT_NOT_BELOW_SITE_RESULT")

    source_ok = not reasons
    mapped_ok = False

    if handler.mode == "ordinary":
        if handler.rekey_result_witness is not None:
            reasons.append("PROD_ORDINARY_HAS_REKEY_WITNESS")
        if handler.expected_result != call.result_type:
            reasons.append("PROD_ORDINARY_HANDLER_BOUND_NOT_ARM_RESULT")
        source_ok = not reasons
        mapped_ok = source_ok
    elif handler.mode == "mapped":
        if handler.resolved_result_type is None:
            reasons.append("PROD_MAPPED_HANDLER_RESULT_WOULD_FALL_BACK_TO_SOURCE_ARM")
        elif handler.expected_result != handler.resolved_result_type:
            reasons.append("PROD_MAPPED_HANDLER_EXPECTED_RESULT_DRIFT")
        if handler.rekey_result_witness is None:
            reasons.append("PROD_REKEY_RUNTIME_REDUCTION_UNEVIDENCED")
        elif handler.expected_result != handler.rekey_result_witness:
            reasons.append("PROD_MAPPED_HANDLER_BOUND_NOT_REKEY_RESULT")
        mapped_ok = not reasons
    else:
        reasons.append("PROD_UNKNOWN_HANDLER_MODE")

    return ProductionCorrespondence(
        ordinary_ok=source_ok,
        mapped_ok=mapped_ok,
        reasons=tuple(sorted(set(reasons))),
        observations=tuple(sorted(set(observations))),
    )
