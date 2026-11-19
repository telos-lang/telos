"""Static audit for portable typed-interception proxy evidence.

This is paper-side correspondence tooling.  It does not execute Telos or load
an artifact.  The final implementation is expected to project proxy creation
into portable semantic recipes, reconstruct it on load, and avoid serializing
process-local runtime identities.

Current production may fail this audit until C10 lands.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True)
class ArtifactPortabilityAudit:
    proxy_creation_projectable: bool
    portable_proxy_pool_present: bool
    handler_requirement_portable: bool
    mapped_provenance_portable: bool
    rest_topology_portable: bool
    loader_reconstructs_proxy_evidence: bool
    process_local_runtime_identity_absent: bool
    reasons: tuple[str, ...]
    observations: tuple[str, ...]


def _any(source: str, markers: tuple[str, ...]) -> bool:
    return any(marker in source for marker in markers)


def audit_sources(
    *,
    projection_source: str,
    portable_semantic_source: str,
    materialize_source: str,
) -> ArtifactPortabilityAudit:
    reasons: list[str] = []
    observations: list[str] = []

    proxy_creation_projectable = (
        "UnportableProxyCreation" not in projection_source
        and _any(
            projection_source,
            (
                "project_proxy_creation",
                "project_proxy_construction",
                "project_proxy_synthesis",
                "proxy_constructions.push",
            ),
        )
    )
    if proxy_creation_projectable:
        observations.append("ARTIFACT_PROXY_CREATION_PROJECTABLE")
    else:
        reasons.append("ARTIFACT_PROXY_CREATION_NOT_PROJECTABLE")

    portable_proxy_pool_present = _any(
        portable_semantic_source,
        (
            "proxy_constructions:",
            "proxy_synthesis:",
            "proxy_surface_plans:",
            "PortableProxyConstruction",
            "PortableProxySynthesis",
        ),
    )
    if portable_proxy_pool_present:
        observations.append("ARTIFACT_PORTABLE_PROXY_POOL_PRESENT")
    else:
        reasons.append("ARTIFACT_PORTABLE_PROXY_POOL_MISSING")

    handler_requirement_portable = _any(
        portable_semantic_source,
        (
            "handler_requirement",
            "handler_invocation",
            "trait_application",
            "requirement_identity",
            "PortableInterceptionHandler",
        ),
    )
    if handler_requirement_portable:
        observations.append("ARTIFACT_HANDLER_REQUIREMENT_PORTABLE")
    else:
        reasons.append("ARTIFACT_HANDLER_REQUIREMENT_NOT_PORTABLE")

    mapped_provenance_portable = _any(
        portable_semantic_source,
        (
            "mapped_provenance",
            "source_arm",
            "MappedArmProvenance",
            "mapped_source_arm",
        ),
    )
    if mapped_provenance_portable:
        observations.append("ARTIFACT_MAPPED_PROVENANCE_PORTABLE")
    else:
        reasons.append("ARTIFACT_MAPPED_PROVENANCE_NOT_PORTABLE")

    rest_topology_portable = _any(
        portable_semantic_source,
        (
            "rest_topology",
            "rest_pattern",
            "symbolic_rest",
            "rest_clause",
            "RestTopology",
        ),
    )
    if rest_topology_portable:
        observations.append("ARTIFACT_REST_TOPOLOGY_PORTABLE")
    else:
        reasons.append("ARTIFACT_REST_TOPOLOGY_NOT_PORTABLE")

    loader_reconstructs_proxy_evidence = _any(
        materialize_source,
        (
            "materialize_proxy_creation",
            "materialize_proxy_construction",
            "materialize_proxy_synthesis",
            "proxy_constructions",
            "proxy_surface_plans",
        ),
    )
    if loader_reconstructs_proxy_evidence:
        observations.append("ARTIFACT_LOADER_RECONSTRUCTS_PROXY_EVIDENCE")
    else:
        reasons.append("ARTIFACT_LOADER_PROXY_RECONSTRUCTION_MISSING")

    portable_text = portable_semantic_source
    forbidden = tuple(
        marker
        for marker in (
            "RuntimeTypeRef::Overlay",
            "RuntimeOverlayTypeNode",
            "ObjRef",
            "ClassId",
            "DispatchWorldId",
            "FrameToken",
            "ContinuationToken",
        )
        if marker in portable_text
    )
    process_local_runtime_identity_absent = not forbidden
    if process_local_runtime_identity_absent:
        observations.append("ARTIFACT_PROCESS_LOCAL_IDENTITIES_ABSENT")
    else:
        reasons.append(
            "ARTIFACT_PROCESS_LOCAL_IDENTITIES_PRESENT:"
            + ",".join(sorted(forbidden))
        )

    return ArtifactPortabilityAudit(
        proxy_creation_projectable=proxy_creation_projectable,
        portable_proxy_pool_present=portable_proxy_pool_present,
        handler_requirement_portable=handler_requirement_portable,
        mapped_provenance_portable=mapped_provenance_portable,
        rest_topology_portable=rest_topology_portable,
        loader_reconstructs_proxy_evidence=loader_reconstructs_proxy_evidence,
        process_local_runtime_identity_absent=process_local_runtime_identity_absent,
        reasons=tuple(sorted(set(reasons))),
        observations=tuple(sorted(set(observations))),
    )


def audit_checkout(root: Path) -> ArtifactPortabilityAudit:
    def read(relative: str) -> str:
        return (root / relative).read_text(encoding="utf-8")

    return audit_sources(
        projection_source=read("telos-core/src/artifact/project.rs"),
        portable_semantic_source=read(
            "telos-compiler-artifact/src/executable/semantic.rs"
        ),
        materialize_source=read(
            "telos-core/src/artifact/semantic_materialize.rs"
        ),
    )
