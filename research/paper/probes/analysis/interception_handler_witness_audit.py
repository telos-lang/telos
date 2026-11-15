"""Source audit for exact typed-interception handler witness execution.

Status: AUTHORED_NOT_RUN / UNCHECKED.

This checker distinguishes existing reusable trait-proof execution machinery
from the missing interception adaptation.

A ready implementation must:
  * retain the compiler-selected ExecutableTraitInvocationSpec;
  * preserve its requirement/antecedent conformance environment;
  * carry compiler-projected stable Site/Arm late-binding identities;
  * merge direct ground RuntimeTypeRef bindings without inference;
  * reject binding conflicts;
  * let the selected stable callable realize in the current dispatch world;
  * stop choosing the handler by ordinary around(_) lookup.

The checker is structural correspondence evidence, not execution proof.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
import re


@dataclass(frozen=True)
class HandlerWitnessAudit:
    exact_trait_pipeline: bool
    evidence_environment_preserved: bool
    current_world_selected_identity: bool
    role_projection_available: bool
    exact_handler_projection_available: bool
    executable_handler_transport_available: bool
    stable_late_binding_roles: bool
    ground_binding_merge: bool
    binding_conflict_rejected: bool
    proxy_carries_exact_witness: bool
    interception_consumes_exact_witness: bool
    ordinary_around_lookup_present: bool
    exact_handler_delivery_ready: bool
    reasons: tuple[str, ...]
    observations: tuple[str, ...]


def _any(source: str, names: tuple[str, ...]) -> bool:
    return any(name in source for name in names)


def audit_sources(
    *,
    chunk_source: str,
    dispatch_source: str,
    interception_source: str,
    semantic_lowering_source: str,
    proxy_semantic_sources: tuple[str, ...] = (),
) -> HandlerWitnessAudit:
    reasons: list[str] = []
    observations: list[str] = []

    exact_trait_pipeline = (
        "pub struct ExecutableTraitInvocationSpec" in chunk_source
        and "pub selection: ExecutableTraitSelectionTarget" in chunk_source
        and "pub type_bindings:" in chunk_source
        and "materialize_trait_environment_in_world" in dispatch_source
        and "invoke_trait_selected" in dispatch_source
    )
    if exact_trait_pipeline:
        observations.append("HANDLER_EXACT_TRAIT_PIPELINE_PRESENT")
    else:
        reasons.append("HANDLER_EXACT_TRAIT_PIPELINE_MISSING")

    evidence_environment_preserved = (
        "requirement_slots" in chunk_source
        and "antecedent_slots" in chunk_source
        and "runtime_conformance_environments" in dispatch_source
        and "spec.antecedent_slots.iter()" in dispatch_source
        and "spec.requirement_slots.iter()" in dispatch_source
    )
    if evidence_environment_preserved:
        observations.append("HANDLER_CONFORMANCE_ENVIRONMENT_PIPELINE_PRESENT")
    else:
        reasons.append("HANDLER_CONFORMANCE_ENVIRONMENT_PIPELINE_MISSING")

    current_world_selected_identity = (
        "trait_binding_for_selection_in_world" in dispatch_source
        and "resolve_conformance_method_in_world" in dispatch_source
        and "spec.selection" in dispatch_source
        and "capture.world()" in dispatch_source
    )
    if current_world_selected_identity:
        observations.append("HANDLER_SELECTED_IDENTITY_REALIZED_IN_CURRENT_WORLD")
    else:
        reasons.append("HANDLER_SELECTED_IDENTITY_CURRENT_WORLD_PATH_MISSING")

    joined_proxy_sources = "\n".join(proxy_semantic_sources)

    role_projection_available = (
        "struct InterceptionHandlerGroundBindings"
        in semantic_lowering_source
        and "project_interception_handler_ground_bindings"
        in semantic_lowering_source
        and "is_interception_handler_trait"
        in semantic_lowering_source
        and "selected_generics.parameters[0]"
        in semantic_lowering_source
        and "selected_generics.parameters[1]"
        in semantic_lowering_source
        and "export_type_parameter"
        in semantic_lowering_source
    )
    if role_projection_available:
        observations.append("HANDLER_STABLE_ROLE_PROJECTION_PRESENT")
    else:
        reasons.append("HANDLER_STABLE_ROLE_PROJECTION_MISSING")

    exact_handler_projection_available = (
        "struct InterceptionHandlerInvocationSpec"
        in semantic_lowering_source
        and "handler_invocation: TraitInvocationSpec"
        in semantic_lowering_source
        and "ground_bindings: InterceptionHandlerGroundBindings"
        in semantic_lowering_source
        and "project_interception_handler_invocation_spec"
        in semantic_lowering_source
        and "project_trait_invocation_spec(selection, snapshot)"
        in semantic_lowering_source
    )
    if exact_handler_projection_available:
        observations.append("HANDLER_EXACT_INVOCATION_PROJECTION_PRESENT")
    else:
        reasons.append("HANDLER_EXACT_INVOCATION_PROJECTION_MISSING")

    # Projection and transport are separate. Runtime-owned executable transport
    # may exist before any generated proxy/stub points at it.
    executable_handler_transport_available = (
        "struct ExecutableInterceptionHandlerSpec"
        in chunk_source
        and "handler_invocation: ExecutableTraitInvocationSpec"
        in chunk_source
        and "site_parameter: StableTypeParameterRef"
        in chunk_source
        and "arm_parameter: StableTypeParameterRef"
        in chunk_source
        and "interception_handlers" in chunk_source
        and "add_interception_handler" in chunk_source
    )
    if executable_handler_transport_available:
        observations.append("HANDLER_EXECUTABLE_TRANSPORT_PRESENT")
    else:
        reasons.append("HANDLER_EXECUTABLE_TRANSPORT_MISSING")

    transport_source = chunk_source + "\n" + joined_proxy_sources
    has_site_role = _any(
        transport_source,
        (
            "site_parameter",
            "site_binding_parameter",
        ),
    )
    has_arm_role = _any(
        transport_source,
        (
            "arm_parameter",
            "arm_binding_parameter",
        ),
    )
    stable_late_binding_roles = has_site_role and has_arm_role
    if stable_late_binding_roles:
        observations.append("HANDLER_STABLE_LATE_BINDING_ROLES_TRANSPORTED")
    else:
        reasons.append("HANDLER_STABLE_LATE_BINDING_ROLE_TRANSPORT_MISSING")

    ground_binding_merge = bool(
        re.search(
            r"(?:materialize_trait_environment|trait_environment)"
            r"[^\n]*(?:ground|late).*bindings",
            dispatch_source,
            re.IGNORECASE,
        )
        or (
            "ground_bindings" in dispatch_source
            and "RuntimeTypeRef" in dispatch_source
            and "RuntimeTypeEnvironment::new" in dispatch_source
        )
    )
    if ground_binding_merge:
        observations.append("HANDLER_GROUND_BINDING_MERGE_PRESENT")
    else:
        reasons.append("HANDLER_GROUND_BINDING_MERGE_MISSING")

    binding_conflict_rejected = bool(
        re.search(
            r"(?:ground|late)[^\n]*binding[^\n]*(?:conflict|disagree|mismatch)",
            dispatch_source,
            re.IGNORECASE,
        )
        or (
            ground_binding_merge
            and "is_some_and(|previous| previous !=" in dispatch_source
        )
    )
    if binding_conflict_rejected:
        observations.append("HANDLER_GROUND_BINDING_CONFLICT_REJECTED")
    else:
        reasons.append("HANDLER_GROUND_BINDING_CONFLICT_REJECTION_MISSING")

    proxy_carries_exact_witness = _any(
        joined_proxy_sources,
        (
            "handler_invocation",
            "handler_trait_invocation",
            "proxy_trait_invocation",
            "ExecutableProxyConstructionSpec",
            "ProxyConstructionLoweringSpec",
            "interception_handler_index",
        ),
    )
    if proxy_carries_exact_witness:
        observations.append("HANDLER_PROXY_CARRIES_EXACT_WITNESS")
    else:
        reasons.append("HANDLER_PROXY_EXACT_WITNESS_LINK_MISSING")

    exact_consume_markers = (
        "handler_invocation",
        "materialize_trait_environment_with_ground_bindings",
        "drive_exact_interception_handler",
        "deliver_selected_trait",
        "invoke_interception_trait",
        "drive_selected_trait",
    )
    interception_consumes_exact_witness = (
        _any(interception_source, exact_consume_markers)
        and (
            "ExecutableInterceptionHandlerSpec" in interception_source
            or "ExecutableTraitInvocationSpec"
            in (interception_source + "\n" + joined_proxy_sources)
        )
    )
    if interception_consumes_exact_witness:
        observations.append("HANDLER_INTERCEPTION_CONSUMES_EXACT_WITNESS")
    else:
        reasons.append("HANDLER_INTERCEPTION_EXACT_WITNESS_CONSUMPTION_MISSING")

    ordinary_around_lookup_present = (
        "AROUND_SELECTOR" in interception_source
        and "resolve_interception_target(" in interception_source
        and "GenericSupply::Handler" in interception_source
    )
    if ordinary_around_lookup_present:
        reasons.append("HANDLER_ORDINARY_AROUND_LOOKUP_STILL_PRESENT")
    else:
        observations.append("HANDLER_ORDINARY_AROUND_LOOKUP_REMOVED")

    generic_inference_for_handler = bool(
        re.search(
            r"interception handler delivery[\s\S]{0,1800}"
            r"GenericSupply::Infer",
            interception_source,
        )
    )
    if generic_inference_for_handler:
        reasons.append("HANDLER_GENERIC_INFERENCE_STILL_PRESENT")

    exact_handler_delivery_ready = (
        exact_trait_pipeline
        and evidence_environment_preserved
        and current_world_selected_identity
        and role_projection_available
        and exact_handler_projection_available
        and executable_handler_transport_available
        and stable_late_binding_roles
        and ground_binding_merge
        and binding_conflict_rejected
        and proxy_carries_exact_witness
        and interception_consumes_exact_witness
        and not ordinary_around_lookup_present
        and not generic_inference_for_handler
        and not reasons
    )

    return HandlerWitnessAudit(
        exact_trait_pipeline=exact_trait_pipeline,
        evidence_environment_preserved=evidence_environment_preserved,
        current_world_selected_identity=current_world_selected_identity,
        role_projection_available=role_projection_available,
        exact_handler_projection_available=exact_handler_projection_available,
        executable_handler_transport_available=executable_handler_transport_available,
        stable_late_binding_roles=stable_late_binding_roles,
        ground_binding_merge=ground_binding_merge,
        binding_conflict_rejected=binding_conflict_rejected,
        proxy_carries_exact_witness=proxy_carries_exact_witness,
        interception_consumes_exact_witness=interception_consumes_exact_witness,
        ordinary_around_lookup_present=ordinary_around_lookup_present,
        exact_handler_delivery_ready=exact_handler_delivery_ready,
        reasons=tuple(sorted(set(reasons))),
        observations=tuple(sorted(set(observations))),
    )


def audit_checkout(root: Path) -> HandlerWitnessAudit:
    def read(relative: str) -> str:
        return (root / relative).read_text(encoding="utf-8")

    return audit_sources(
        chunk_source=read("telos-core/src/chunk.rs"),
        dispatch_source=read("telos-core/src/vm/dispatch.rs"),
        interception_source=read("telos-core/src/vm/interception.rs"),
        semantic_lowering_source=read(
            "telos-core/src/modules/semantic_lowering.rs"
        ),
        proxy_semantic_sources=(),
    )
