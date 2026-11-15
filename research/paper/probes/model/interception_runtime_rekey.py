"""Production-shaped result-only Rekey correspondence model.

This module models the missing executable bridge between:
  * a concrete selected source RuntimeCallKey; and
  * an independently normalized result-mapped target surface.

It deliberately requires compiler-preserved mapping provenance. Canonical
SurfaceRouteArm rows carry no declaration identity and may be reordered after
signature rewriting, so target correspondence is not inferred from row
position or vague structural resemblance.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

from __future__ import annotations

from dataclasses import dataclass

from .core import TypeGraph, TypeId
from .interception_production_bridge import RuntimeCallKeySnapshot


@dataclass(frozen=True)
class ResultMapDerivation:
    source_surface: TypeId
    target_surface: TypeId
    transform_id: str


@dataclass(frozen=True)
class StructuralSurfaceArm:
    selector: str
    arguments: tuple[TypeId, ...]
    result: TypeId
    is_final: bool = False
    routable: bool = True


@dataclass(frozen=True)
class ResultMapApplication:
    transform_id: str
    source_result: TypeId
    target_result: TypeId


@dataclass(frozen=True)
class RuntimeRekeyConstruction:
    ok: bool
    target_key: RuntimeCallKeySnapshot | None = None
    reasons: tuple[str, ...] = ()


def construct_result_only_runtime_rekey(
    graph: TypeGraph,
    *,
    source_arm_key: RuntimeCallKeySnapshot,
    source_arguments: tuple[TypeId, ...],
    derivation: ResultMapDerivation,
    application: ResultMapApplication,
    target_arms: tuple[StructuralSurfaceArm, ...],
) -> RuntimeRekeyConstruction:
    """Construct the target Call<T> key for one source selected Arm.

    Authority is split intentionally:
      * derivation proves which source/target surfaces participate in the
        result mapping and names the mapping operation;
      * application independently states the mapped result for this exact
        source Arm result;
      * target_arms is the independently extracted normalized target-surface
        selector entry.

    No target row position or declaration identity is trusted.
    """

    reasons: list[str] = []

    if not source_arm_key.intercepted:
        reasons.append("REKEY_SOURCE_NOT_INTERCEPTED")
    if derivation.source_surface != source_arm_key.surface:
        reasons.append("REKEY_SOURCE_SURFACE_MISMATCH")
    if application.transform_id != derivation.transform_id:
        reasons.append("REKEY_TRANSFORM_ID_MISMATCH")
    if application.source_result != source_arm_key.result:
        reasons.append("REKEY_APPLICATION_SOURCE_RESULT_MISMATCH")

    known = (
        derivation.source_surface,
        derivation.target_surface,
        source_arm_key.result,
        application.source_result,
        application.target_result,
        *source_arguments,
    )
    if any(type_id not in graph.types for type_id in known):
        reasons.append("REKEY_UNKNOWN_TYPE")

    # P3's first production target is result mapping only: argument domains
    # remain exactly the selected source Arm argument domain.
    candidates = tuple(
        arm
        for arm in target_arms
        if arm.selector == source_arm_key.selector
        and arm.arguments == source_arguments
        and arm.routable
        and not arm.is_final
    )
    if not candidates:
        reasons.append("REKEY_TARGET_CORRESPONDING_ARM_MISSING")
    elif len(candidates) != 1:
        reasons.append("REKEY_TARGET_CORRESPONDING_ARM_AMBIGUOUS")
    else:
        target = candidates[0]
        if target.result != application.target_result:
            reasons.append("REKEY_TARGET_RESULT_NOT_MAPPED_RESULT")

    if reasons:
        return RuntimeRekeyConstruction(
            False,
            reasons=tuple(sorted(set(reasons))),
        )

    target = candidates[0]
    return RuntimeRekeyConstruction(
        True,
        RuntimeCallKeySnapshot(
            surface=derivation.target_surface,
            selector=source_arm_key.selector,
            generics=source_arm_key.generics,
            pack_kind=source_arm_key.pack_kind,
            pack=source_arm_key.pack,
            result=target.result,
            # Rekey grants Call<T>, not Intercepted<T> authority.
            intercepted=False,
        ),
    )


def rekey_matches_handler_expected_result(
    construction: RuntimeRekeyConstruction,
    expected_result: TypeId,
) -> bool:
    return (
        construction.ok
        and construction.target_key is not None
        and construction.target_key.result == expected_result
    )
