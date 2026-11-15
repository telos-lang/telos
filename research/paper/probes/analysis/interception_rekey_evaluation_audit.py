"""Source audit for the result-only Rekey type-evaluation seam.

Status: AUTHORED_NOT_RUN / UNCHECKED.

This checker records the implementation shape behind the minimal result-only
Rekey design:

* semantic MapResults applies and normalizes the transform before runtime;
* semantic type application beta-reduces TypeLambda through the lambda arena;
* runtime ground instantiation is substitution/grounding, not a general
  TypeLambda evaluator;
* runtime associated projections can reduce Arm::Result from a ground CallKey;
* route-arm result templates already use RuntimeTypeRecipe::Template grounding;
* portable TypeNode has no Surface/SurfaceRow node in the audited schema.

The checker is structural, not semantic certification.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
import re


@dataclass(frozen=True)
class RekeyEvaluationAudit:
    source_correspondence_ok: bool
    canonical_rekey_identity_available: bool
    runtime_rekey_constructor_available: bool
    runtime_rekey_recipe_grounding_available: bool
    runtime_late_binding_merge_available: bool
    semantic_transform_prelowered: bool
    runtime_template_grounding_available: bool
    runtime_general_lambda_grounding: bool
    runtime_surface_rows_available: bool
    reasons: tuple[str, ...]
    observations: tuple[str, ...]


def audit_sources(
    *,
    projection_source: str,
    store_source: str,
    runtime_environment_source: str,
    route_reflection_source: str,
    type_node_source: str,
    dispatch_identity_source: str,
    runtime_overlay_source: str,
) -> RekeyEvaluationAudit:
    reasons: list[str] = []
    observations: list[str] = []

    canonical_rekey_identity_available = (
        "pub rekey: DeclarationId" in dispatch_identity_source
        and 'DeclarationId::new(module, "Rekey".into())' in dispatch_identity_source
        and "pub fn is_rekey" in dispatch_identity_source
        and "pub fn is_canonical_rekey" in dispatch_identity_source
    )
    if not canonical_rekey_identity_available:
        reasons.append("REKEY_CANONICAL_DISPATCH_IDENTITY_MISSING")
    else:
        observations.append("REKEY_CANONICAL_DISPATCH_IDENTITY_AVAILABLE")

    runtime_rekey_constructor_available = (
        "pub(crate) struct RuntimeResultRekeyWitness"
        in runtime_overlay_source
        and "pub(crate) fn rekey_result_call_key"
        in runtime_overlay_source
        and "if !source.intercepted" in runtime_overlay_source
        and "source.surface != witness.source_surface"
        in runtime_overlay_source
        and "selector: source.selector" in runtime_overlay_source
        and "generics: source.generics.clone()" in runtime_overlay_source
        and "pack: source.pack.clone()" in runtime_overlay_source
        and "result: witness.mapped_result" in runtime_overlay_source
        and "intercepted: false" in runtime_overlay_source
    )
    if not runtime_rekey_constructor_available:
        reasons.append("REKEY_RUNTIME_GROUND_CONSTRUCTOR_MISSING")
    else:
        observations.append("REKEY_RUNTIME_GROUND_CONSTRUCTOR_AVAILABLE")

    runtime_late_binding_merge_available = (
        "pub(crate) fn with_binding_checked"
        in runtime_environment_source
        and "bindings[index].1 != value"
        in runtime_environment_source
        and "return None;"
        in runtime_environment_source
    )
    if not runtime_late_binding_merge_available:
        reasons.append("REKEY_RUNTIME_LATE_BINDING_MERGE_MISSING")
    else:
        observations.append("REKEY_RUNTIME_LATE_BINDING_MERGE_AVAILABLE")

    runtime_rekey_recipe_grounding_available = (
        "pub(crate) fn ground_result_rekey_witness"
        in runtime_environment_source
        and ".with_binding_checked(arm_parameter, source_arm)?"
        in runtime_environment_source
        and "instantiate_ground_type_recipe("
        in runtime_environment_source
        and "RuntimeResultRekeyWitness::new("
        in runtime_environment_source
        and "!source_key.intercepted"
        in runtime_environment_source
        and "source_key.surface != source_surface"
        in runtime_environment_source
    )
    if not runtime_rekey_recipe_grounding_available:
        reasons.append("REKEY_RUNTIME_RECIPE_GROUNDING_HELPER_MISSING")
    else:
        observations.append("REKEY_RUNTIME_RECIPE_GROUNDING_HELPER_AVAILABLE")

    semantic_transform_prelowered = (
        "fn map_structural_payload" in projection_source
        and "apply_type_form(transform_fn, &[payload])" in projection_source
        and "normalize_type(store, applied, context)" in projection_source
    )
    if not semantic_transform_prelowered:
        reasons.append("REKEY_SEMANTIC_TRANSFORM_NOT_PRELOWERED")

    semantic_lambda_reduction = (
        "TypeData::Lambda(lambda_id)" in store_source
        and "arena.beta_reduce" in store_source
    )
    if not semantic_lambda_reduction:
        reasons.append("REKEY_SEMANTIC_TYPE_LAMBDA_BETA_REDUCTION_MISSING")

    associated_projection_grounding = (
        "TypeNode::AssociatedProjection" in runtime_environment_source
        and "call_key_projection(context, subject, &requirement)"
        in runtime_environment_source
    )
    if not associated_projection_grounding:
        reasons.append("REKEY_RUNTIME_ARM_PROJECTION_GROUNDING_MISSING")

    runtime_template_grounding_available = (
        "fn arm_result_template" in route_reflection_source
        and "RuntimeTypeRecipe::Template(template)" in route_reflection_source
        and "instantiate_type_recipe" in route_reflection_source
    )
    if not runtime_template_grounding_available:
        reasons.append("REKEY_RUNTIME_RESULT_TEMPLATE_GROUNDING_MISSING")

    overlay_lambda_present = (
        "RuntimeOverlayTypeNode::TypeLambda" in runtime_environment_source
    )
    overlay_lambda_ground_rejected = bool(
        re.search(
            r"RuntimeOverlayTypeNode::TypeLambda[^\n]*"
            r"(?:\n[^\n]*){0,3}"
            r"mode\s*!=\s*RecipeInstantiationMode::Ground",
            runtime_environment_source,
        )
    )

    base_ground_fallback = (
        "_ if mode == RecipeInstantiationMode::Ground => None"
        in runtime_environment_source
    )
    explicit_base_lambda_grounding = bool(
        re.search(
            r"TypeNode::TypeLambda\s*\([^)]*\)\s*=>",
            runtime_environment_source,
        )
    )
    explicit_static_application_grounding = bool(
        re.search(
            r"TypeNode::StaticApplication\s*\([^)]*\)\s*=>",
            runtime_environment_source,
        )
    )

    runtime_general_lambda_grounding = (
        explicit_base_lambda_grounding
        or explicit_static_application_grounding
        or (overlay_lambda_present and not overlay_lambda_ground_rejected)
    )

    if runtime_general_lambda_grounding:
        observations.append("REKEY_RUNTIME_GENERAL_TYPE_EVALUATION_PRESENT")
    else:
        if not overlay_lambda_present:
            observations.append("REKEY_RUNTIME_OVERLAY_TYPE_LAMBDA_NOT_OBSERVED")
        if not base_ground_fallback:
            reasons.append("REKEY_RUNTIME_GROUND_FAIL_CLOSED_FALLBACK_MISSING")
        else:
            observations.append("REKEY_RUNTIME_RAW_TYPE_EVALUATION_FAILS_CLOSED")

    type_node_enum = type_node_source
    runtime_surface_rows_available = bool(
        re.search(
            r"\b(?:Surface|SurfaceRow)\s*\(",
            type_node_enum,
        )
        or re.search(
            r"\b(?:Surface|SurfaceRow)\s*\{",
            type_node_enum,
        )
    )
    if runtime_surface_rows_available:
        observations.append("REKEY_PORTABLE_RUNTIME_SURFACE_ROW_NODE_PRESENT")
    else:
        observations.append("REKEY_NO_PORTABLE_RUNTIME_SURFACE_ROW_NODE")

    if (
        semantic_transform_prelowered
        and runtime_template_grounding_available
        and associated_projection_grounding
        and not runtime_general_lambda_grounding
    ):
        observations.append(
            "REKEY_PRELOWERED_RESULT_RECIPE_IS_MINIMAL_CURRENT_SEAM"
        )

    return RekeyEvaluationAudit(
        source_correspondence_ok=not reasons,
        canonical_rekey_identity_available=canonical_rekey_identity_available,
        runtime_rekey_constructor_available=runtime_rekey_constructor_available,
        runtime_rekey_recipe_grounding_available=runtime_rekey_recipe_grounding_available,
        runtime_late_binding_merge_available=runtime_late_binding_merge_available,
        semantic_transform_prelowered=semantic_transform_prelowered,
        runtime_template_grounding_available=runtime_template_grounding_available,
        runtime_general_lambda_grounding=runtime_general_lambda_grounding,
        runtime_surface_rows_available=runtime_surface_rows_available,
        reasons=tuple(sorted(set(reasons))),
        observations=tuple(sorted(set(observations))),
    )


def audit_checkout(root: Path) -> RekeyEvaluationAudit:
    def read(relative: str) -> str:
        return (root / relative).read_text(encoding="utf-8")

    return audit_sources(
        projection_source=read("telos-semantic/src/types/projection.rs"),
        store_source=read("telos-semantic/src/types/store.rs"),
        runtime_environment_source=read(
            "telos-core/src/typing/environment.rs"
        ),
        route_reflection_source=read(
            "telos-core/src/primitive/route_reflection.rs"
        ),
        type_node_source=read("telos-type-meta/src/type_node.rs"),
        dispatch_identity_source=read(
            "telos-semantic/src/core_surface/identity.rs"
        ),
        runtime_overlay_source=read("telos-core/src/typing/overlay.rs"),
    )
