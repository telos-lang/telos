"""Production-shaped result-only Rekey correspondence model.

This module models the minimal executable bridge between:
  * a concrete selected source RuntimeCallKey; and
  * compiler-certified result-map evidence carrying a pre-lowered mapped-result
    recipe.

Construction authority does NOT come from scanning a normalized target surface.
Canonical SurfaceRouteArm rows carry no declaration identity and are not
transported as the runtime type graph used by the audited VM. Structural target
arms remain useful only as an independent audit/oracle input.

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
    derivation_id: str
    kind: str = "MapResults"


@dataclass(frozen=True)
class PreloweredMappedResultRecipe:
    """Finite stand-in for a compiler-emitted runtime type recipe.

    source_result is the source Arm::Result that the abstract recipe is
    parameterized by in this finite model. mapped_result is the result after
    grounding that recipe with the actual source Arm key.
    """

    derivation_id: str
    arm_parameter: str
    source_result: TypeId
    mapped_result: TypeId


@dataclass(frozen=True)
class StructuralSurfaceArm:
    selector: str
    arguments: tuple[TypeId, ...]
    result: TypeId
    is_final: bool = False
    routable: bool = True


@dataclass(frozen=True)
class RuntimeRekeyConstruction:
    ok: bool
    target_key: RuntimeCallKeySnapshot | None = None
    reasons: tuple[str, ...] = ()


@dataclass(frozen=True)
class RekeySurfaceAudit:
    ok: bool
    reasons: tuple[str, ...] = ()


def construct_result_only_runtime_rekey(
    graph: TypeGraph,
    *,
    source_arm_key: RuntimeCallKeySnapshot,
    derivation: ResultMapDerivation,
    recipe: PreloweredMappedResultRecipe,
) -> RuntimeRekeyConstruction:
    """Construct the target Call<T> key from certified mapped-result evidence.

    Authority is split intentionally:
      * derivation certifies which source/target surfaces participate in the
        MapResults correspondence;
      * recipe is compiler-emitted after semantic mapping has already applied
        and normalized the transform;
      * source_arm_key is the actual runtime-selected source Arm.

    The runtime model does not inspect a target surface row and does not use a
    handler's declared/instantiated return type as construction authority.
    """

    reasons: list[str] = []

    if not source_arm_key.intercepted:
        reasons.append("REKEY_SOURCE_NOT_INTERCEPTED")
    if derivation.kind != "MapResults":
        reasons.append("REKEY_DERIVATION_NOT_RESULT_MAP")
    if derivation.source_surface != source_arm_key.surface:
        reasons.append("REKEY_SOURCE_SURFACE_MISMATCH")
    if recipe.derivation_id != derivation.derivation_id:
        reasons.append("REKEY_RECIPE_DERIVATION_MISMATCH")
    if not recipe.arm_parameter:
        reasons.append("REKEY_RECIPE_ARM_PARAMETER_MISSING")
    if recipe.source_result != source_arm_key.result:
        reasons.append("REKEY_RECIPE_BOUND_TO_NON_ARM_RESULT")

    known = (
        derivation.source_surface,
        derivation.target_surface,
        source_arm_key.result,
        recipe.source_result,
        recipe.mapped_result,
    )
    if any(type_id not in graph.types for type_id in known):
        reasons.append("REKEY_UNKNOWN_TYPE")

    if reasons:
        return RuntimeRekeyConstruction(
            False,
            reasons=tuple(sorted(set(reasons))),
        )

    return RuntimeRekeyConstruction(
        True,
        RuntimeCallKeySnapshot(
            surface=derivation.target_surface,
            selector=source_arm_key.selector,
            generics=source_arm_key.generics,
            pack_kind=source_arm_key.pack_kind,
            pack=source_arm_key.pack,
            result=recipe.mapped_result,
            intercepted=False,
        ),
    )


def audit_rekey_against_normalized_surface(
    construction: RuntimeRekeyConstruction,
    *,
    source_arguments: tuple[TypeId, ...],
    target_arms: tuple[StructuralSurfaceArm, ...],
) -> RekeySurfaceAudit:
    """Independent oracle check against a normalized target surface snapshot.

    This is deliberately NOT called by the construction function. A runtime
    implementation that has no portable SurfaceRowData need not perform this
    scan; a compiler/test adapter may use it to check that emitted Rekey
    evidence agrees with semantic surface normalization.
    """

    reasons: list[str] = []
    if not construction.ok or construction.target_key is None:
        return RekeySurfaceAudit(
            False,
            ("REKEY_SURFACE_AUDIT_NO_CONSTRUCTED_KEY",),
        )

    key = construction.target_key
    candidates = tuple(
        arm
        for arm in target_arms
        if arm.selector == key.selector
        and arm.arguments == source_arguments
        and arm.routable
        and not arm.is_final
    )

    if not candidates:
        reasons.append("REKEY_TARGET_CORRESPONDING_ARM_MISSING")
    elif len(candidates) != 1:
        reasons.append("REKEY_TARGET_CORRESPONDING_ARM_AMBIGUOUS")
    elif candidates[0].result != key.result:
        reasons.append("REKEY_TARGET_RESULT_NOT_RECIPE_RESULT")

    return RekeySurfaceAudit(
        not reasons,
        tuple(sorted(set(reasons))),
    )


def rekey_matches_handler_expected_result(
    construction: RuntimeRekeyConstruction,
    expected_result: TypeId,
) -> bool:
    """Handler result is checked against Rekey; it does not define Rekey."""

    return (
        construction.ok
        and construction.target_key is not None
        and construction.target_key.result == expected_result
    )
