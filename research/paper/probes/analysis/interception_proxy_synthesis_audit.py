"""Static production audit for proxy-stub synthesis.

Typed interception has substantial downstream VM machinery, but that machinery
is only executable when Proxy.of / Proxy.transforming synthesize generated
proxy types and route stubs that divert ordinary sends into InterceptionRequest.

This audit separates:
  * representation support (MethodKind::ProxyStub, interception delivery);
  * actual proxy construction/stub installation;
  * transformer-specific dual contracts (source handler Site vs mapped external
    caller contract).

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

from __future__ import annotations

from dataclasses import dataclass
import re


@dataclass(frozen=True)
class ProxySynthesisAudit:
    ordinary_ready: bool
    transforming_ready: bool
    reasons: tuple[str, ...]
    observations: tuple[str, ...]


def _method_body(source: str, name: str) -> tuple[str, str] | None:
    pattern = re.compile(
        rf"(?P<head>(?:native\s+)?Self\.{re.escape(name)}<.*?>"
        rf".*?)\{{(?P<body>.*?)\n\s*\}}",
        re.DOTALL,
    )
    match = pattern.search(source)
    if match is None:
        return None
    return match.group("head"), match.group("body")


def audit_proxy_synthesis(
    *,
    proxy_source: str,
    method_source: str,
    interception_source: str,
    synthesis_sources: tuple[str, ...],
    dispatch_sources: tuple[str, ...],
) -> ProxySynthesisAudit:
    reasons: list[str] = []
    observations: list[str] = []
    ordinary_blockers: list[str] = []
    transform_blockers: list[str] = []

    ordinary_native = "native Self.of<" in proxy_source
    ordinary = _method_body(proxy_source, "of")
    if not ordinary_native and ordinary is None:
        ordinary_blockers.append("PROXY_OF_DECLARATION_NOT_FOUND")
    elif not ordinary_native:
        ordinary_blockers.append("PROXY_OF_NOT_NATIVE_SYNTHESIS_ENTRY")
        assert ordinary is not None
        _, body = ordinary
        if re.fullmatch(r"\s*target\s*", body):
            ordinary_blockers.append("PROXY_OF_PLACEHOLDER_RETURNS_TARGET")
    else:
        observations.append("PROXY_OF_NATIVE_SYNTHESIS_ENTRY_DECLARED")

    transforming_native = "native Self.transforming<" in proxy_source
    transforming = _method_body(proxy_source, "transforming")
    if not transforming_native and transforming is None:
        transform_blockers.append(
            "PROXY_TRANSFORMING_DECLARATION_NOT_FOUND"
        )
    elif not transforming_native:
        transform_blockers.append(
            "PROXY_TRANSFORMING_NOT_NATIVE_SYNTHESIS_ENTRY"
        )
        assert transforming is not None
        _, body = transforming
        if re.fullmatch(r"\s*target\s*", body):
            transform_blockers.append(
                "PROXY_TRANSFORMING_PLACEHOLDER_RETURNS_TARGET"
            )
    else:
        observations.append(
            "PROXY_TRANSFORMING_NATIVE_SYNTHESIS_ENTRY_DECLARED"
        )

    if "ProxyStub" in method_source:
        observations.append("PROXY_STUB_METHOD_KIND_EXISTS")
    else:
        ordinary_blockers.append("PROXY_STUB_METHOD_KIND_MISSING")

    if (
        "pub struct InterceptionRequest" in interception_source
        and "pub fn deliver_interception" in interception_source
    ):
        observations.append("PROXY_INTERCEPTION_DELIVERY_PLUMBING_EXISTS")
    else:
        ordinary_blockers.append("PROXY_INTERCEPTION_DELIVERY_MISSING")

    synthesis_text = "\n".join(synthesis_sources)
    construction_patterns = (
        "kind: MethodKind::ProxyStub",
        "MethodKind::ProxyStub,",
        "MethodKind::ProxyStub)",
        "synthesize_proxy_stub",
        "install_proxy_stub",
        "generate_proxy_stub",
    )
    if any(pattern in synthesis_text for pattern in construction_patterns):
        observations.append("PROXY_STUB_CONSTRUCTION_HOOK_FOUND")
    else:
        ordinary_blockers.append(
            "PROXY_STUB_CONSTRUCTION_NOT_FOUND"
        )

    dispatch_text = "\n".join(dispatch_sources)
    diversion_patterns = (
        "deliver_interception(",
        "InterceptionRequest {",
        "InterceptionRequest::",
    )
    if any(pattern in dispatch_text for pattern in diversion_patterns):
        observations.append("PROXY_STUB_DISPATCH_DIVERSION_FOUND")
    else:
        ordinary_blockers.append(
            "PROXY_STUB_DISPATCH_DIVERSION_NOT_FOUND"
        )

    for field, observation in (
        ("pub selector: Symbol", "PROXY_REQUEST_EXACT_SELECTOR_PRESENT"),
        ("pub type_arguments:", "PROXY_REQUEST_FIXED_G_PRESENT"),
        ("pub access_class:", "PROXY_REQUEST_CREATOR_CLASS_AUTHORITY_PRESENT"),
        ("pub access_origin:", "PROXY_REQUEST_CREATOR_ORIGIN_AUTHORITY_PRESENT"),
    ):
        if field in interception_source:
            observations.append(observation)
        else:
            ordinary_blockers.append(
                "PROXY_REQUEST_REQUIRED_FIELD_MISSING:" + field
            )

    if (
        "lookup_rest_method" in interception_source
        and "selector: Symbol" in interception_source
    ):
        observations.append(
            "PROXY_VM_CAN_RESOLVE_REST_FROM_EXACT_SELECTOR"
        )

    request_start = interception_source.find(
        "pub struct InterceptionRequest"
    )
    request_end = interception_source.find(
        "enum GenericSupply",
        request_start,
    )
    request = (
        interception_source[request_start:request_end]
        if request_start >= 0 and request_end >= 0
        else ""
    )
    dual_contract_markers = (
        "source_site_contract",
        "handler_site_contract",
        "external_caller_contract",
        "caller_result_type",
        "exposed_surface",
        "caller_surface",
    )
    if any(marker in request for marker in dual_contract_markers):
        observations.append(
            "PROXY_TRANSFORM_DUAL_CONTRACT_STATE_CANDIDATE_PRESENT"
        )
    else:
        transform_blockers.append(
            "PROXY_TRANSFORM_SOURCE_SITE_AND_EXTERNAL_CALLER_CONFLATED"
        )

    if "Rekey" in synthesis_text or "rekey" in synthesis_text:
        observations.append("PROXY_TRANSFORM_REKEY_HOOK_CANDIDATE_PRESENT")
    else:
        transform_blockers.append(
            "PROXY_TRANSFORM_RUNTIME_REKEY_HOOK_NOT_FOUND"
        )

    reasons.extend(ordinary_blockers)
    reasons.extend(transform_blockers)
    ordinary_ready = not ordinary_blockers
    transforming_ready = ordinary_ready and not transform_blockers

    return ProxySynthesisAudit(
        ordinary_ready=ordinary_ready,
        transforming_ready=transforming_ready,
        reasons=tuple(sorted(set(reasons))),
        observations=tuple(sorted(set(observations))),
    )
