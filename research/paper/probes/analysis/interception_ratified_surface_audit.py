"""Static paper-side audit for ratified typed-interception residue.

The audit intentionally reads production source but does not modify or execute
it.  It is a negative-evidence gate for the final correspondence pass: the
ratified source hierarchy must be present and withdrawn Rekey/text-lookup
machinery must be absent.  Current production is allowed to fail this audit
until the corresponding implementation phases land.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True)
class RatifiedSurfaceAudit:
    universe_evidence_hierarchy: bool
    invocation_uses_call_site: bool
    proceed_uses_arm_of: bool
    transformation_surface_present: bool
    executable_rekey_absent: bool
    runtime_rekey_absent: bool
    handler_text_lookup_absent: bool
    reasons: tuple[str, ...]
    observations: tuple[str, ...]


def audit_sources(
    *,
    dispatch_universe: str,
    function_universe: str,
    proxy_universe: str,
    runtime_sources: tuple[str, ...] = (),
) -> RatifiedSurfaceAudit:
    reasons: list[str] = []
    observations: list[str] = []

    universe_evidence_hierarchy = (
        all(
            marker in dispatch_universe
            for marker in (
                "trait CallSite<",
                "trait Call<",
                "trait ArmOf<",
                "trait Intercepted<",
                "trait MappedArmOf<",
            )
        )
        and "Call<S> |= CallSite<S>" in dispatch_universe
        and "ArmOf<S> |= CallSite<S>" in dispatch_universe
        and "Intercepted<S> |= ArmOf<S>" in dispatch_universe
    )
    if universe_evidence_hierarchy:
        observations.append("RATIFIED_EVIDENCE_HIERARCHY_PRESENT")
    else:
        reasons.append("RATIFIED_EVIDENCE_HIERARCHY_MISSING")

    invocation_uses_call_site = (
        "class Invocation<" in dispatch_universe
        and "Site |= CallSite<S>" in dispatch_universe
        and "Arm |= Intercepted<S>" in dispatch_universe
    )
    if invocation_uses_call_site:
        observations.append("INVOCATION_CALLSITE_BOUND_PRESENT")
    else:
        reasons.append("INVOCATION_CALLSITE_BOUND_MISSING")

    proceed_uses_arm_of = (
        "class Proceed<" in function_universe
        and "Arm |= ArmOf<S>" in function_universe
    )
    if proceed_uses_arm_of:
        observations.append("PROCEED_ARMOF_BOUND_PRESENT")
    else:
        reasons.append("PROCEED_ARMOF_BOUND_MISSING")

    transformation_surface_present = all(
        marker in dispatch_universe + "\n" + proxy_universe
        for marker in (
            "class Transformation<",
            "trait LowerArguments<",
            "trait TransformSend<",
            "TransformedSurface<",
        )
    )
    if transformation_surface_present:
        observations.append("TRANSFORMATION_SURFACE_PRESENT")
    else:
        reasons.append("TRANSFORMATION_SURFACE_MISSING")

    executable_rekey_absent = (
        "intrinsic type Rekey<" not in dispatch_universe
        and "Rekey<" not in proxy_universe
        and "rekeyedResult" not in proxy_universe
    )
    if executable_rekey_absent:
        observations.append("EXECUTABLE_REKEY_ABSENT")
    else:
        reasons.append("EXECUTABLE_REKEY_STILL_PRESENT")

    runtime_text = "\n".join(runtime_sources)
    runtime_rekey_absent = not any(
        marker in runtime_text
        for marker in (
            "RuntimeResultRekeyWitness",
            "rekey_result_call_key",
            "ground_result_rekey_witness",
            "rekey_selected_arm",
        )
    )
    if runtime_rekey_absent:
        observations.append("RUNTIME_REKEY_ABSENT")
    else:
        reasons.append("RUNTIME_REKEY_STILL_PRESENT")

    handler_text_lookup_absent = not any(
        marker in runtime_text
        for marker in (
            "InterceptionHandler::Lookup",
            "AROUND_SELECTOR",
            '"intercept(around)"',
        )
    )
    if handler_text_lookup_absent:
        observations.append("HANDLER_TEXT_LOOKUP_ABSENT")
    else:
        reasons.append("HANDLER_TEXT_LOOKUP_STILL_PRESENT")

    return RatifiedSurfaceAudit(
        universe_evidence_hierarchy=universe_evidence_hierarchy,
        invocation_uses_call_site=invocation_uses_call_site,
        proceed_uses_arm_of=proceed_uses_arm_of,
        transformation_surface_present=transformation_surface_present,
        executable_rekey_absent=executable_rekey_absent,
        runtime_rekey_absent=runtime_rekey_absent,
        handler_text_lookup_absent=handler_text_lookup_absent,
        reasons=tuple(sorted(set(reasons))),
        observations=tuple(sorted(set(observations))),
    )


def audit_checkout(root: Path) -> RatifiedSurfaceAudit:
    def read(relative: str) -> str:
        return (root / relative).read_text(encoding="utf-8")

    runtime_paths = (
        "telos-core/src/typing/overlay.rs",
        "telos-core/src/typing/environment.rs",
        "telos-core/src/vm/interception.rs",
        "telos-core/src/vm/proxy.rs",
    )
    return audit_sources(
        dispatch_universe=read("packages/universe/src/callable/dispatch.telos"),
        function_universe=read("packages/universe/src/callable/function.telos"),
        proxy_universe=read("packages/universe/src/proxy.telos"),
        runtime_sources=tuple(read(path) for path in runtime_paths),
    )
