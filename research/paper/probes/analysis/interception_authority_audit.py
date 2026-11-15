"""Static source audit for typed-interception authority/reflection boundaries.

This checker reads production source files from a Telos checkout. It is intended
to make TI-P11 source-audit evidence reproducible without treating absence of
one reflection path as a proof of non-forgeability.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
import re


@dataclass(frozen=True)
class AuthorityAuditResult:
    ok: bool
    reasons: tuple[str, ...]
    observations: tuple[str, ...]


SENSITIVE_INVOCATION_MEMBERS = (
    "target",
    "interceptor",
    "call",
    "siteKey",
    "armKey",
    "accessClass",
    "accessOrigin",
    "rawCall",
    "rawTarget",
)


def _balanced_block(source: str, marker: str) -> str | None:
    start = source.find(marker)
    if start < 0:
        return None
    brace = source.find("{", start)
    if brace < 0:
        return None
    depth = 0
    for index in range(brace, len(source)):
        char = source[index]
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return source[brace + 1 : index]
    return None


def _public_member_names(block: str) -> tuple[str, ...]:
    names: set[str] = set()
    for raw in block.splitlines():
        line = raw.strip()
        if (
            not line
            or line.startswith("//")
            or line.startswith("///")
            or line.startswith("internal ")
        ):
            continue
        match = re.match(
            r"(?:native\s+)?(?:primitive\s+)?([A-Za-z_][A-Za-z0-9_]*)"
            r"\s*(?:<|\(|->)",
            line,
        )
        if match:
            names.add(match.group(1))
    return tuple(sorted(names))


def audit_sources(
    *,
    dispatch_source: str,
    function_source: str,
    heap_interception_source: str,
    descriptor_materialize_source: str,
    reflection_sources: tuple[str, ...],
    object_source: str,
    impls_source: str,
    dispatch_identity_source: str,
) -> AuthorityAuditResult:
    reasons: list[str] = []
    observations: list[str] = []

    invocation = _balanced_block(
        dispatch_source,
        "class Invocation<",
    )
    if invocation is None:
        reasons.append("AUTH_INVOCATION_SURFACE_NOT_FOUND")
    else:
        members = _public_member_names(invocation)
        observations.append(
            "AUTH_INVOCATION_PUBLIC_MEMBERS=" + ",".join(members)
        )
        leaked = sorted(
            set(members) & set(SENSITIVE_INVOCATION_MEMBERS)
        )
        if leaked:
            reasons.append(
                "AUTH_INVOCATION_EXPOSES_SENSITIVE_MEMBER:"
                + ",".join(leaked)
            )
        for required in (
            "arguments",
            "selector",
            "typeArguments",
            "message",
            "proceed",
            "forward",
        ):
            if required not in members:
                reasons.append(
                    "AUTH_INVOCATION_EXPECTED_MEMBER_MISSING:" + required
                )
        if re.search(r"\binit\s+Self\b", invocation):
            reasons.append("AUTH_INVOCATION_SOURCE_CONSTRUCTOR_DECLARED")
        else:
            observations.append("AUTH_INVOCATION_HAS_NO_SOURCE_INIT")

    proceed = _balanced_block(
        function_source,
        "class Proceed<",
    )
    if proceed is None:
        reasons.append("AUTH_PROCEED_SURFACE_NOT_FOUND")
    elif re.search(r"\binit\s+Self\b", proceed):
        reasons.append("AUTH_PROCEED_SOURCE_CONSTRUCTOR_DECLARED")
    else:
        observations.append("AUTH_PROCEED_HAS_NO_SOURCE_INIT")

    marker = (
        "pub struct InterceptionCall"
        if "pub struct InterceptionCall" in heap_interception_source
        else "pub(crate) struct InterceptionCall"
        if "pub(crate) struct InterceptionCall" in heap_interception_source
        else None
    )
    if marker is None:
        reasons.append("AUTH_INTERCEPTION_CALL_TYPE_NOT_FOUND")
        call_block = None
    else:
        call_block = _balanced_block(
            heap_interception_source,
            marker,
        )
        observations.append(
            "AUTH_INTERCEPTION_CALL_TYPE_VISIBILITY="
            + ("public" if marker.startswith("pub struct") else "crate")
        )
    if call_block is None:
        reasons.append("AUTH_INTERCEPTION_CALL_BODY_NOT_FOUND")
    else:
        if re.search(
            r"(?m)^\s*pub\s+(?:target|arm|site_key|arm_key|access_class|access_origin)\s*:",
            call_block,
        ):
            reasons.append("AUTH_INTERCEPTION_CALL_SENSITIVE_FIELD_PUBLIC")

    materialize_rejects_call_key = (
        "RuntimeOverlayTypeNode::CallKey(_)"
        in descriptor_materialize_source
        and "runtime call keys have no canonical TypeDescriptor case"
        in descriptor_materialize_source
    )
    if not materialize_rejects_call_key:
        reasons.append(
            "AUTH_CALL_KEY_DESCRIPTOR_MATERIALIZATION_BOUNDARY_MISSING"
        )
    else:
        observations.append(
            "AUTH_CALL_KEY_CANONICAL_DESCRIPTOR_MATERIALIZATION_REJECTED"
        )

    if any(
        "Object::Interception" in source
        for source in reflection_sources
    ):
        reasons.append("AUTH_GENERIC_REFLECTION_BRANCHES_ON_INTERCEPTION")
    else:
        observations.append(
            "AUTH_NO_GENERIC_REFLECTION_INTERCEPTION_BRANCH_FOUND"
        )

    canonical_sealing = (
        "DispatchUniverseIds::is_canonical_dispatch_capability"
        in impls_source
        and "DiagnosticCode::ConformanceCompilerDerivedTrait"
        in impls_source
    )
    if not canonical_sealing:
        reasons.append("AUTH_DISPATCH_EXPLICIT_IMPL_SEAL_MISSING")
    else:
        observations.append("AUTH_DISPATCH_EXPLICIT_IMPLS_SEALED")

    identity_has_call = re.search(
        r"decl\s*==\s*&self\.call\b",
        dispatch_identity_source,
    )
    identity_has_intercepted = re.search(
        r"decl\s*==\s*&self\.intercepted\b",
        dispatch_identity_source,
    )
    if not identity_has_call:
        reasons.append("AUTH_CALL_NOT_IN_DISPATCH_SEAL_SET")
    if not identity_has_intercepted:
        reasons.append("AUTH_INTERCEPTED_NOT_IN_DISPATCH_SEAL_SET")
    if identity_has_call and identity_has_intercepted:
        observations.append(
            "AUTH_CALL_AND_INTERCEPTED_IN_CANONICAL_DISPATCH_SEAL_SET"
        )

    raw_attr_lines = [
        line.strip()
        for line in object_source.splitlines()
        if "rawAttributes" in line
    ]
    if not raw_attr_lines:
        reasons.append("AUTH_RAW_ATTRIBUTES_DECLARATION_NOT_FOUND")
    elif any(
        not line.startswith("internal ")
        and not line.startswith("//")
        and not line.startswith("///")
        for line in raw_attr_lines
    ):
        reasons.append("AUTH_RAW_ATTRIBUTES_NOT_INTERNAL")
    else:
        observations.append("AUTH_RAW_ATTRIBUTES_INTERNAL_ONLY")

    return AuthorityAuditResult(
        ok=not reasons,
        reasons=tuple(sorted(set(reasons))),
        observations=tuple(sorted(set(observations))),
    )


def audit_checkout(root: Path) -> AuthorityAuditResult:
    def read(relative: str) -> str:
        return (root / relative).read_text(encoding="utf-8")

    return audit_sources(
        dispatch_source=read("packages/universe/src/type/dispatch.telos"),
        function_source=read("packages/universe/src/callable/function.telos"),
        heap_interception_source=read(
            "telos-core/src/heap/interception.rs"
        ),
        descriptor_materialize_source=read(
            "telos-core/src/typing/descriptor_materialize.rs"
        ),
        reflection_sources=(
            read("telos-core/src/primitive/reflection.rs"),
            read("telos-core/src/heap/reflection.rs"),
            read("telos-core/src/primitive/route_reflection.rs"),
            read("telos-core/src/heap/route_reflection.rs"),
        ),
        object_source=read("packages/universe/src/object.telos"),
        impls_source=read("telos-semantic/src/impls.rs"),
        dispatch_identity_source=read(
            "telos-semantic/src/core_surface/identity.rs"
        ),
    )


def main() -> int:
    import argparse

    parser = argparse.ArgumentParser()
    parser.add_argument(
        "root",
        type=Path,
        help="Telos repository checkout root",
    )
    args = parser.parse_args()
    result = audit_checkout(args.root.resolve())
    for observation in result.observations:
        print("OBSERVE", observation)
    for reason in result.reasons:
        print("FAIL", reason)
    return 0 if result.ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
