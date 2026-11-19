#!/usr/bin/env python3
"""Run only the fast paper-side typed-interception extension controls.

This command intentionally does *not* run:
  * Cargo or any Rust test;
  * the full Python model suite;
  * the Coq P3 gate;
  * benchmarks;
  * GitHub Actions.

It is a small authoring loop for the ratified extension controls added after
the 2026-11-19 production re-audit. Passing it is CHECKED_MODEL / audit-unit
evidence only; it must not promote CHECKED_PROOF or CHECKED_IMPLEMENTATION.
"""

from __future__ import annotations

import sys
from pathlib import Path
import unittest


MODULES = (
    "research.paper.probes.model.test_interception_transform_extensions",
    "research.paper.probes.model.test_interception_generic_families",
    "research.paper.probes.model.test_interception_evidence_roles",
    "research.paper.probes.model.test_interception_artifact_recipe",
    "research.paper.probes.model.test_interception_lower_arguments",
    "research.paper.probes.model.test_interception_mapped_admission_negatives",
    "research.paper.probes.model.test_interception_rest_cache_extensions",
    "research.paper.probes.model.test_interception_generated_differential",
    "research.paper.probes.model.test_interception_forward_authority",
    "research.paper.probes.model.test_interception_live_proceed",
    "research.paper.probes.model.test_interception_structural_surface",
    "research.paper.probes.model.test_interception_live_handler",
    "research.paper.probes.runtime.test_interception_trace_transform_extensions",
    "research.paper.probes.analysis.test_interception_ratified_surface_audit",
    "research.paper.probes.analysis.test_interception_artifact_portability_audit",
    "research.paper.probes.analysis.test_typed_interception_paper_consistency_audit",
    "research.paper.probes.analysis.test_typed_interception_future_evidence_audit",
    "research.paper.probes.analysis.test_typed_interception_claim_promotion_audit",
    "research.paper.probes.evidence.test_validate_typed_interception_manifest",
    "research.paper.probes.evidence.test_typed_interception_templates",
    "research.paper.probes.evidence.test_typed_interception_future_manifests",
    "research.paper.probes.evidence.test_typed_interception_future_experiments",
    "research.paper.probes.evidence.test_validate_typed_interception_experiment_result",
    "research.paper.probes.evidence.test_validate_typed_interception_subclaims",
)


def main() -> int:
    root = Path(__file__).resolve().parents[3]
    sys.path.insert(0, str(root))

    loader = unittest.defaultTestLoader
    suite = loader.loadTestsFromNames(MODULES)
    result = unittest.TextTestRunner(verbosity=1).run(suite)

    print(
        "typed-interception quick checks: "
        f"run={result.testsRun} "
        f"failures={len(result.failures)} "
        f"errors={len(result.errors)} "
        f"skipped={len(result.skipped)}"
    )
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    raise SystemExit(main())
