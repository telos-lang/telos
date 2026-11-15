"""Source audit for concrete transformed caller Result construction.

Status: AUTHORED_NOT_RUN / UNCHECKED.

This checker is intentionally structural. It verifies that the audited Telos
source still has the implementation shape on which the production caller-result
correspondence relies:

* ProtocolMapResults maps arm return types, not argument domains;
* final/non-routable arms are skipped by mapping;
* typed-route residual results are formed from RouteApplication.results rather
  than all candidates;
* the residual type is built with TypeStore::union;
* Proxy.transforming remains visibly a placeholder body returning target unless
  a real synthesis hook replaces that source shape.

It does not prove semantic equivalence of arbitrary Rust programs and must not be
used as execution evidence.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
import re


@dataclass(frozen=True)
class CallerResultAudit:
    source_correspondence_ok: bool
    executable_transform_ready: bool
    reasons: tuple[str, ...]
    observations: tuple[str, ...]


def _between(source: str, start: str, end: str) -> str | None:
    begin = source.find(start)
    if begin < 0:
        return None
    finish = source.find(end, begin + len(start))
    if finish < 0:
        return source[begin:]
    return source[begin:finish]


def audit_sources(
    *,
    projection_source: str,
    call_source: str,
    store_source: str,
    proxy_source: str,
    proxy_runtime_sources: tuple[str, ...] = (),
) -> CallerResultAudit:
    reasons: list[str] = []
    observations: list[str] = []

    mapping = _between(
        projection_source,
        "fn map_surface_arms(",
        "fn normalize_type_pack_lane(",
    )
    if mapping is None:
        reasons.append("CALLER_RESULT_MAP_SURFACE_ARMS_NOT_FOUND")
    else:
        if "arm.is_final || !arm.routable" not in mapping:
            reasons.append("CALLER_RESULT_MAP_DOES_NOT_SKIP_FINAL_OR_NONROUTABLE")

        result_branch = _between(
            mapping,
            "if results {",
            "} else {",
        )
        if result_branch is None:
            reasons.append("CALLER_RESULT_RESULT_ONLY_BRANCH_NOT_FOUND")
        else:
            if "callable.return_type = apply(" not in result_branch:
                reasons.append("CALLER_RESULT_RETURN_NOT_MAPPED")
            if re.search(r"parameter\.ty\s*=|parameters\s*=", result_branch):
                reasons.append("CALLER_RESULT_RESULT_MAP_MUTATES_ARGUMENT_DOMAIN")

        if "parameter.ty = apply(" not in mapping:
            observations.append("CALLER_RESULT_ARGUMENT_MAP_BRANCH_NOT_OBSERVED")

    map_results_branch = _between(
        projection_source,
        "IntrinsicTypeOperation::ProtocolMapResults",
        "fn map_surface_arms(",
    )
    if map_results_branch is None or "map_surface_arms" not in map_results_branch:
        reasons.append("CALLER_RESULT_MAPRESULTS_NOT_ROUTED_THROUGH_ARM_MAPPING")

    route = _between(
        call_source,
        "fn apply_route_call(",
        "fn apply_resolved_callable_unnormalized(",
    )
    if route is None:
        reasons.append("CALLER_RESULT_ROUTE_APPLICATION_NOT_FOUND")
    else:
        if "RouteApplication::Static { arm }" not in route:
            reasons.append("CALLER_RESULT_STATIC_ARM_CASE_NOT_FOUND")
        if "arm_signatures[arm].clone()" not in route:
            reasons.append("CALLER_RESULT_STATIC_CASE_NOT_ARM_SIGNATURE")

        residual = _between(
            route,
            "RouteApplication::Residual",
            "Err(error)",
        )
        if residual is None:
            reasons.append("CALLER_RESULT_RESIDUAL_CASE_NOT_FOUND")
        else:
            if "results.iter()" not in residual:
                reasons.append("CALLER_RESULT_RESIDUAL_NOT_KEYED_BY_RESULT_ARMS")
            result_construction = _between(
                residual,
                "let result_types",
                "residual.return_type",
            )
            if (
                result_construction is not None
                and "candidates.iter()" in result_construction
            ):
                reasons.append(
                    "CALLER_RESULT_RESIDUAL_USES_CANDIDATES_FOR_RESULTS"
                )
            if "ctx.store.union(&result_types)" not in residual:
                reasons.append("CALLER_RESULT_RESIDUAL_NOT_CANONICAL_UNION")

        if "apply_route(&mut env, route, &route_arguments)" not in route:
            reasons.append("CALLER_RESULT_ROUTE_SELECTION_SHAPE_CHANGED")
        if re.search(r"apply_route\([^\)]*expected", route, re.DOTALL):
            reasons.append("CALLER_RESULT_EXPECTED_TYPE_ENTERS_ROUTE_SELECTION")

    union = _between(
        store_source,
        "pub fn union(&mut self, members: &[TypeId]) -> TypeId",
        "fn collect_union_members",
    )
    if union is None:
        reasons.append("CALLER_RESULT_UNION_CONSTRUCTOR_NOT_FOUND")
    else:
        for required, code in (
            ("collect_union_members", "CALLER_RESULT_UNION_NOT_FLATTENED"),
            ("flattened.dedup()", "CALLER_RESULT_UNION_NOT_DEDUPED"),
            ("t == self.any()", "CALLER_RESULT_UNION_ANY_ABSORPTION_NOT_FOUND"),
            ("t != self.never()", "CALLER_RESULT_UNION_NEVER_NORMALIZATION_NOT_FOUND"),
            ("TypeData::Union", "CALLER_RESULT_UNION_TYPE_NOT_INTERNED"),
        ):
            if required not in union:
                reasons.append(code)

    transforming = re.search(
        r"Self\.transforming<[^>]*>.*?\{(?P<body>.*?)\n\s*\}",
        proxy_source,
        re.DOTALL,
    )
    executable_transform_ready = False
    if transforming is None:
        reasons.append("CALLER_RESULT_PROXY_TRANSFORMING_DECLARATION_NOT_FOUND")
    else:
        body = transforming.group("body")
        if re.search(r"^\s*target\s*$", body, re.MULTILINE):
            observations.append("CALLER_RESULT_PROXY_TRANSFORMING_PLACEHOLDER_TARGET")
        else:
            observations.append("CALLER_RESULT_PROXY_TRANSFORMING_BODY_CHANGED")

    runtime_text = "\n".join(proxy_runtime_sources)
    if any(
        marker in runtime_text
        for marker in (
            "ProxyStub",
            "synthesize_proxy",
            "proxy_synthesis",
            "transforming_proxy",
        )
    ):
        executable_transform_ready = True
        observations.append("CALLER_RESULT_PROXY_RUNTIME_HOOK_CANDIDATE_PRESENT")
    else:
        observations.append("CALLER_RESULT_NO_PROXY_RUNTIME_HOOK_IN_AUDITED_SOURCES")

    return CallerResultAudit(
        source_correspondence_ok=not reasons,
        executable_transform_ready=executable_transform_ready,
        reasons=tuple(sorted(set(reasons))),
        observations=tuple(sorted(set(observations))),
    )


def audit_checkout(root: Path) -> CallerResultAudit:
    def read(relative: str) -> str:
        return (root / relative).read_text(encoding="utf-8")

    runtime_paths = (
        "telos-core/src/primitive/interception.rs",
        "telos-core/src/vm/interception.rs",
        "telos-core/src/compiler/lib/mod.rs",
    )
    runtime_sources = tuple(
        read(path) for path in runtime_paths if (root / path).exists()
    )

    return audit_sources(
        projection_source=read("telos-semantic/src/types/projection.rs"),
        call_source=read("telos-semantic/src/checker/call.rs"),
        store_source=read("telos-semantic/src/types/store.rs"),
        proxy_source=read("packages/universe/src/proxy.telos"),
        proxy_runtime_sources=runtime_sources,
    )
