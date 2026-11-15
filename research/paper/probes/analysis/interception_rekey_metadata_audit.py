"""Source audit for typed-interception Rekey metadata placement.

Status: AUTHORED_NOT_RUN / UNCHECKED.

The audit distinguishes reusable compiler/runtime infrastructure from the
missing proxy-transform authority transport. It deliberately does not demand
that mapping metadata be added to ordinary RouteArmLoweringSpec.

Current desired seam:
  semantic proxy/transform witness
    -> executable semantic-pool projection
    -> portable semantic-pool representation
    -> generated proxy class/stub descriptor
    -> InterceptionRequest transform reference
    -> runtime Rekey construction

Mapped-result type transport should reuse RuntimeTypeRecipe. Source/target
semantic surfaces must not be smuggled through ordinary TypeNode recipes.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
import re


@dataclass(frozen=True)
class RekeyMetadataPlacementAudit:
    transport_ready: bool
    route_arm_clean: bool
    runtime_type_recipe_reusable: bool
    exact_trait_witness_reusable: bool
    portable_schema_support: bool
    proxy_stub_has_descriptor_link: bool
    request_has_transform_witness: bool
    reasons: tuple[str, ...]
    observations: tuple[str, ...]


def _has_any(source: str, names: tuple[str, ...]) -> bool:
    return any(name in source for name in names)


def audit_sources(
    *,
    semantic_lowering_source: str,
    chunk_source: str,
    portable_semantic_source: str,
    artifact_materialize_source: str,
    artifact_semantic_source: str,
    metadata_export_source: str,
    membership_source: str,
    method_source: str,
    interception_source: str,
) -> RekeyMetadataPlacementAudit:
    reasons: list[str] = []
    observations: list[str] = []

    route_arm_match = re.search(
        r"pub struct RouteArmLoweringSpec\s*\{(?P<body>.*?)\n\}",
        semantic_lowering_source,
        re.DOTALL,
    )
    if route_arm_match is None:
        reasons.append("REKEY_METADATA_ROUTE_ARM_SPEC_NOT_FOUND")
        route_arm_clean = False
    else:
        route_arm_body = route_arm_match.group("body")
        route_arm_clean = not re.search(
            r"rekey|map_results|mapped_result|proxy|transform",
            route_arm_body,
            re.IGNORECASE,
        )
        if route_arm_clean:
            observations.append("REKEY_METADATA_ROUTE_ARM_REMAINS_DECLARATION_LOCAL")
        else:
            reasons.append("REKEY_METADATA_WRONGLY_ATTACHED_TO_ROUTE_ARM")

    runtime_type_recipe_reusable = (
        "pub struct ExecutableSemanticPool" in chunk_source
        and "RuntimeTypeRecipe" in chunk_source
        and "fn runtime_type_recipe" in artifact_materialize_source
        and "PortableRuntimeTypeRecipeV1::Template" in artifact_materialize_source
        and "fn remap_runtime_type_recipe" in artifact_semantic_source
    )
    if runtime_type_recipe_reusable:
        observations.append("REKEY_METADATA_RUNTIME_TYPE_RECIPE_PIPELINE_EXISTS")
    else:
        reasons.append("REKEY_METADATA_RUNTIME_TYPE_RECIPE_PIPELINE_MISSING")

    exact_trait_witness_reusable = (
        "pub struct ExecutableTraitInvocationSpec" in chunk_source
        and "pub selection: ExecutableTraitSelectionTarget" in chunk_source
        and "pub type_bindings:" in chunk_source
        and "trait_invocations: Vec<PortableTraitInvocationV1>"
        in portable_semantic_source
    )
    if exact_trait_witness_reusable:
        observations.append("REKEY_METADATA_EXACT_TRAIT_WITNESS_PIPELINE_EXISTS")
    else:
        reasons.append("REKEY_METADATA_EXACT_TRAIT_WITNESS_PIPELINE_MISSING")

    portable_schema_support = (
        "PortableSemanticPoolPreExactValueTypesV1" in portable_semantic_source
        and "PortableSemanticPoolPreReifiedV1" in portable_semantic_source
        and "impl From<PortableSemanticPoolPre" in portable_semantic_source
    )
    if portable_schema_support:
        observations.append("REKEY_METADATA_SCHEMA_COMPATIBILITY_PATTERN_EXISTS")
    else:
        reasons.append("REKEY_METADATA_SCHEMA_COMPATIBILITY_PATTERN_MISSING")

    query_only_surface = (
        "ScopedTypeData::Surface(_)" in metadata_export_source
        and "ScopedTypeData::SurfaceRow(_)" in metadata_export_source
        and "MetadataExportError::QueryOnlyTypeProjection"
        in metadata_export_source
    )
    if query_only_surface:
        observations.append("REKEY_METADATA_SURFACE_ROWS_QUERY_ONLY_IN_TYPE_EXPORT")
    else:
        reasons.append("REKEY_METADATA_SURFACE_QUERY_ONLY_BOUNDARY_NOT_FOUND")

    structural_runtime_precedent = (
        "pub struct SurfaceTestSpec" in membership_source
        and "pub struct SurfaceRowSpec" in membership_source
        and "pub enum SurfaceTypeTerm" in membership_source
    )
    if structural_runtime_precedent:
        observations.append("REKEY_METADATA_STRUCTURAL_SURFACE_RUNTIME_PRECEDENT_EXISTS")
    else:
        observations.append("REKEY_METADATA_STRUCTURAL_SURFACE_PRECEDENT_NOT_FOUND")

    executable_pool_has_proxy = _has_any(
        chunk_source,
        (
            "proxy_constructions:",
            "proxy_synthesis:",
            "rekey_specs:",
            "result_map_rekeys:",
        ),
    )
    if not executable_pool_has_proxy:
        reasons.append("REKEY_METADATA_EXECUTABLE_PROXY_POOL_MISSING")
    else:
        observations.append("REKEY_METADATA_EXECUTABLE_PROXY_POOL_PRESENT")

    portable_pool_has_proxy = _has_any(
        portable_semantic_source,
        (
            "proxy_constructions:",
            "proxy_synthesis:",
            "rekey_specs:",
            "result_map_rekeys:",
        ),
    )
    if not portable_pool_has_proxy:
        reasons.append("REKEY_METADATA_PORTABLE_PROXY_POOL_MISSING")
    else:
        observations.append("REKEY_METADATA_PORTABLE_PROXY_POOL_PRESENT")

    proxy_stub_match = re.search(
        r"ProxyStub(?P<payload>\s*\([^)]*\))?",
        method_source,
    )
    if proxy_stub_match is None:
        reasons.append("REKEY_METADATA_PROXY_STUB_KIND_MISSING")
        proxy_stub_has_descriptor_link = False
    else:
        proxy_stub_has_descriptor_link = bool(proxy_stub_match.group("payload"))
        class_descriptor = _has_any(
            method_source,
            (
                "proxy_descriptor",
                "proxy_synthesis",
                "proxy_spec",
            ),
        )
        proxy_stub_has_descriptor_link = (
            proxy_stub_has_descriptor_link or class_descriptor
        )
        if proxy_stub_has_descriptor_link:
            observations.append("REKEY_METADATA_PROXY_STUB_DESCRIPTOR_LINK_PRESENT")
        else:
            reasons.append("REKEY_METADATA_PROXY_STUB_DESCRIPTOR_LINK_MISSING")

    request_match = re.search(
        r"pub struct InterceptionRequest\s*\{(?P<body>.*?)\n\}",
        interception_source,
        re.DOTALL,
    )
    if request_match is None:
        reasons.append("REKEY_METADATA_INTERCEPTION_REQUEST_NOT_FOUND")
        request_has_transform_witness = False
    else:
        request = request_match.group("body")
        request_has_transform_witness = bool(
            re.search(
                r"transform|rekey|proxy_spec|proxy_synthesis|handler_invocation",
                request,
                re.IGNORECASE,
            )
        )
        if request_has_transform_witness:
            observations.append("REKEY_METADATA_REQUEST_TRANSFORM_WITNESS_PRESENT")
        else:
            reasons.append("REKEY_METADATA_REQUEST_TRANSFORM_WITNESS_MISSING")

    handler_dynamic_lookup = (
        "let selector = self.interner.intern(AROUND_SELECTOR)" in interception_source
        and "resolve_interception_target(" in interception_source
    )
    if handler_dynamic_lookup:
        observations.append("REKEY_METADATA_HANDLER_AROUND_STILL_RUNTIME_RESOLVED")
    else:
        observations.append("REKEY_METADATA_HANDLER_DELIVERY_SHAPE_CHANGED")

    transport_ready = (
        route_arm_clean
        and runtime_type_recipe_reusable
        and exact_trait_witness_reusable
        and portable_schema_support
        and executable_pool_has_proxy
        and portable_pool_has_proxy
        and proxy_stub_has_descriptor_link
        and request_has_transform_witness
        and not reasons
    )

    return RekeyMetadataPlacementAudit(
        transport_ready=transport_ready,
        route_arm_clean=route_arm_clean,
        runtime_type_recipe_reusable=runtime_type_recipe_reusable,
        exact_trait_witness_reusable=exact_trait_witness_reusable,
        portable_schema_support=portable_schema_support,
        proxy_stub_has_descriptor_link=proxy_stub_has_descriptor_link,
        request_has_transform_witness=request_has_transform_witness,
        reasons=tuple(sorted(set(reasons))),
        observations=tuple(sorted(set(observations))),
    )


def audit_checkout(root: Path) -> RekeyMetadataPlacementAudit:
    def read(relative: str) -> str:
        return (root / relative).read_text(encoding="utf-8")

    return audit_sources(
        semantic_lowering_source=read(
            "telos-core/src/modules/semantic_lowering.rs"
        ),
        chunk_source=read("telos-core/src/chunk.rs"),
        portable_semantic_source=read(
            "telos-compiler-artifact/src/executable/semantic.rs"
        ),
        artifact_materialize_source=read(
            "telos-core/src/artifact/semantic_materialize.rs"
        ),
        artifact_semantic_source=read(
            "telos-core/src/artifact/semantic.rs"
        ),
        metadata_export_source=read(
            "telos-semantic/src/metadata/export.rs"
        ),
        membership_source=read("telos-core/src/typing/membership.rs"),
        method_source=read("telos-core/src/method/object.rs"),
        interception_source=read("telos-core/src/vm/interception.rs"),
    )
