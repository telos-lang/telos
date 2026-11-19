import json
from pathlib import Path
import tempfile
import unittest

from .typed_interception_future_evidence_audit import (
    REQUIRED_EXPERIMENTS,
    REQUIRED_MANIFESTS,
    audit_checkout,
)


class FutureEvidenceAuditTests(unittest.TestCase):
    def test_empty_checkout_reports_missing_required_cases(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (
                root / "research/paper/probes/evidence/future-manifests"
            ).mkdir(parents=True)
            (
                root / "research/paper/probes/evidence/future-experiments"
            ).mkdir(parents=True)

            result = audit_checkout(root)

            self.assertFalse(result.manifests_complete)
            self.assertFalse(result.experiments_complete)
            self.assertTrue(
                any(
                    reason.startswith("FUTURE_MANIFESTS_MISSING:")
                    for reason in result.reasons
                )
            )
            self.assertTrue(
                any(
                    reason.startswith("FUTURE_EXPERIMENTS_MISSING:")
                    for reason in result.reasons
                )
            )

    def test_required_case_sets_are_nonempty_and_disjoint_by_filename(self):
        self.assertTrue(REQUIRED_MANIFESTS)
        self.assertTrue(REQUIRED_EXPERIMENTS)
        self.assertFalse(REQUIRED_MANIFESTS & REQUIRED_EXPERIMENTS)


if __name__ == "__main__":
    unittest.main()
