"""Static audit of typed-interception conjunctive parent promotion.

This audit delegates semantic validation to the canonical subclaim validator
and cross-checks the cross-paper claim ledger. It is evidence bookkeeping, not
a compiler/runtime probe and not a substitute for child-level production data.
"""

from __future__ import annotations

from dataclasses import dataclass
import json
from pathlib import Path

from research.paper.probes.evidence.validate_typed_interception_subclaims import (
    SubclaimError,
    validate_claim_ledger_alignment,
    validate_status,
)


@dataclass(frozen=True)
class ClaimPromotionAudit:
    valid: bool
    observations: tuple[str, ...]
    reasons: tuple[str, ...]


def audit_checkout(root: Path) -> ClaimPromotionAudit:
    evidence = root / "research/paper/probes/evidence"
    status_path = evidence / "typed-interception-subclaim-status.json"
    ledger_path = evidence / "claim-ledger.md"

    reasons: list[str] = []
    observations: list[str] = []

    try:
        document = json.loads(status_path.read_text(encoding="utf-8"))
        if not isinstance(document, dict):
            raise SubclaimError("subclaim status top level must be object")
        observations.extend(validate_status(document))
        observations.extend(
            validate_claim_ledger_alignment(
                document,
                ledger_path.read_text(encoding="utf-8"),
            )
        )
    except (OSError, json.JSONDecodeError, SubclaimError) as error:
        reasons.append(f"CLAIM_PROMOTION_INVALID:{error}")

    return ClaimPromotionAudit(
        valid=not reasons,
        observations=tuple(observations),
        reasons=tuple(reasons),
    )
