"""Focused controls for conjunctive claim-promotion auditing."""

import json
from pathlib import Path
import tempfile
import unittest

from .typed_interception_claim_promotion_audit import audit_checkout


class ClaimPromotionAuditTests(unittest.TestCase):
    def test_malformed_checkout_is_reported_as_blocker(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            evidence = root / "research/paper/probes/evidence"
            evidence.mkdir(parents=True)
            (evidence / "typed-interception-subclaim-status.json").write_text(
                "{}",
                encoding="utf-8",
            )
            (evidence / "claim-ledger.md").write_text(
                "",
                encoding="utf-8",
            )

            result = audit_checkout(root)

            self.assertFalse(result.valid)
            self.assertTrue(result.reasons)
            self.assertTrue(
                result.reasons[0].startswith("CLAIM_PROMOTION_INVALID:")
            )

    def test_current_checkout_is_expected_to_have_four_parent_observations_and_four_alignment_observations(self):
        root = Path(__file__).resolve().parents[4]
        result = audit_checkout(root)

        self.assertTrue(result.valid, result.reasons)
        self.assertEqual(len(result.observations), 8)


if __name__ == "__main__":
    unittest.main()
