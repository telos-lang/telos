#!/usr/bin/env python3
"""Report typed-interception production-readiness blockers without executing Telos.

This is a structural paper-side reporter. It runs only static audits over the
checkout and emits JSON. It does not invoke Cargo, Coq, benchmarks, the full
Python model suite, or CI.

Exit status is zero by default even when blockers are present, because current
development is expected to be incomplete. Pass --strict to return nonzero when
any audited blocker remains.
"""

from __future__ import annotations

import argparse
from dataclasses import asdict
import json
from pathlib import Path

from research.paper.probes.analysis.interception_artifact_portability_audit import (
    audit_checkout as audit_artifacts,
)
from research.paper.probes.analysis.interception_ratified_surface_audit import (
    audit_checkout as audit_ratified_surface,
)
from research.paper.probes.analysis.typed_interception_paper_consistency_audit import (
    audit_checkout as audit_paper_consistency,
)
from research.paper.probes.analysis.typed_interception_future_evidence_audit import (
    audit_checkout as audit_future_evidence,
)
from research.paper.probes.analysis.typed_interception_claim_promotion_audit import (
    audit_checkout as audit_claim_promotion,
)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[3],
        help="repository checkout root",
    )
    parser.add_argument(
        "--strict",
        action="store_true",
        help="return nonzero while any audited blocker remains",
    )
    args = parser.parse_args(argv)

    root = args.root.resolve()
    surface = audit_ratified_surface(root)
    artifacts = audit_artifacts(root)
    paper_consistency = audit_paper_consistency(root)
    future_evidence = audit_future_evidence(root)
    claim_promotion = audit_claim_promotion(root)

    document = {
        "kind": "typed-interception-readiness",
        "execution": "static-source-audit-only",
        "root": str(root),
        "audits": {
            "ratified_surface": asdict(surface),
            "artifact_portability": asdict(artifacts),
            "paper_consistency": asdict(paper_consistency),
            "future_evidence": asdict(future_evidence),
            "claim_promotion": asdict(claim_promotion),
        },
    }
    blockers = (
        tuple(surface.reasons)
        + tuple(artifacts.reasons)
        + tuple(paper_consistency.reasons)
        + tuple(future_evidence.reasons)
        + tuple(claim_promotion.reasons)
    )
    document["blocker_count"] = len(blockers)
    document["blockers"] = sorted(set(blockers))

    print(json.dumps(document, indent=2, sort_keys=True))
    return 1 if args.strict and blockers else 0


if __name__ == "__main__":
    raise SystemExit(main())
