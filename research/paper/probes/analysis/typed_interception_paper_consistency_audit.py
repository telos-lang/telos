"""Static consistency audit for normative typed-interception paper assets.

Historical filenames and run records may mention withdrawn designs; the current
architecture, trace contract and canonical templates may not state those
designs as current semantics.
"""

from __future__ import annotations

from dataclasses import dataclass
import json
from pathlib import Path


@dataclass(frozen=True)
class PaperConsistencyAudit:
    schema3_templates: bool
    ratified_trace_contract: bool
    ratified_proof_architecture: bool
    reasons: tuple[str, ...]


def audit_documents(
    *,
    manifest_template: str,
    trace_template: str,
    trace_contract: str,
    proof_architecture: str,
) -> PaperConsistencyAudit:
    reasons: list[str] = []

    try:
        manifest = json.loads(manifest_template)
        trace = json.loads(trace_template)
    except json.JSONDecodeError:
        manifest = trace = {}
        reasons.append("EVIDENCE_TEMPLATE_JSON_INVALID")

    stale_fields = {
        "arm",
        "entry_target_arm",
        "handler_mode",
        "handler_result_bound",
        "caller_result_type",
        "rekey_arm",
    }
    call = {}
    calls = manifest.get("calls") if isinstance(manifest, dict) else None
    if isinstance(calls, dict) and calls:
        first = next(iter(calls.values()))
        if isinstance(first, dict):
            call = first

    schema3_templates = (
        manifest.get("schema_version") == 3
        and trace.get("schema_version") == 3
        and {"site", "site_mode", "exposed_arm", "source_arm", "transform"}
        <= set(call)
        and not (stale_fields & set(call))
    )
    if not schema3_templates:
        reasons.append("EVIDENCE_TEMPLATES_NOT_RATIFIED_SCHEMA3")

    stale_trace_phrases = (
        "manifest and trace use schema version 2",
        "Required exactly once for a non-final mapped handler",
        "target-final routes bypass interception",
        "handler_result_bound = RekeyArm.Result",
    )
    ratified_trace_contract = (
        "schema version 3" in trace_contract.lower()
        and all(
            phrase not in trace_contract
            for phrase in stale_trace_phrases
        )
        and "Finality has **no mediation semantics**" in trace_contract
        and "source-preselection event" in trace_contract
    )
    if not ratified_trace_contract:
        reasons.append("TRACE_CONTRACT_STILL_PRE_RATIFICATION")

    stale_architecture_phrases = (
        "TI-P2 Arm-rekey result",
        "TI-P10 Finality:** target-final routes bypass interception",
        "returns Rekey<Arm,T>::Result",
    )
    ratified_proof_architecture = (
        "TI-P2 Exposed-arm transformation" in proof_architecture
        and all(
            phrase not in proof_architecture
            for phrase in stale_architecture_phrases
        )
        and "finality constrains inheritance/replacement only"
        in proof_architecture
    )
    if not ratified_proof_architecture:
        reasons.append("PROOF_ARCHITECTURE_STILL_PRE_RATIFICATION")

    return PaperConsistencyAudit(
        schema3_templates=schema3_templates,
        ratified_trace_contract=ratified_trace_contract,
        ratified_proof_architecture=ratified_proof_architecture,
        reasons=tuple(sorted(set(reasons))),
    )


def audit_checkout(root: Path) -> PaperConsistencyAudit:
    def read(relative: str) -> str:
        return (root / relative).read_text(encoding="utf-8")

    return audit_documents(
        manifest_template=read(
            "research/paper/probes/evidence/"
            "typed-interception-manifest-template.json"
        ),
        trace_template=read(
            "research/paper/probes/evidence/"
            "typed-interception-trace-template.json"
        ),
        trace_contract=read(
            "research/paper/typed-interception/trace-contract.md"
        ),
        proof_architecture=read(
            "research/paper/probes/PROOF-ARCHITECTURE.md"
        ),
    )
