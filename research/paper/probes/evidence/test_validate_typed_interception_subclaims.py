"""Controls for the conjunctive typed-interception promotion validator."""

import copy
import json
from pathlib import Path
import unittest

from .validate_typed_interception_subclaims import (
    SubclaimError,
    validate_claim_ledger_alignment,
    validate_status,
)


STATUS_PATH = Path(__file__).with_name(
    "typed-interception-subclaim-status.json"
)
CLAIM_LEDGER_PATH = Path(__file__).with_name("claim-ledger.md")


class SubclaimPromotionValidatorTests(unittest.TestCase):
    def setUp(self):
        self.document = json.loads(
            STATUS_PATH.read_text(encoding="utf-8")
        )

    def test_current_canonical_status_is_valid(self):
        observations = validate_status(self.document)
        self.assertEqual(len(observations), 4)

    def test_current_claim_ledger_matches_canonical_parent_states(self):
        observations = validate_claim_ledger_alignment(
            self.document,
            CLAIM_LEDGER_PATH.read_text(encoding="utf-8"),
        )
        self.assertEqual(len(observations), 4)

    def test_parent_cannot_promote_with_blocked_or_inconclusive_child(self):
        mutant = copy.deepcopy(self.document)
        mutant["parents"]["TI-P1"]["production_state"] = (
            "CHECKED_IMPLEMENTATION"
        )
        with self.assertRaisesRegex(
            SubclaimError,
            "parent promoted",
        ):
            validate_status(mutant)

    def test_scoped_child_cannot_satisfy_broader_parent(self):
        mutant = copy.deepcopy(self.document)
        parent = mutant["parents"]["TI-P1"]
        for child in parent["children"].values():
            child["production_state"] = "CHECKED_IMPLEMENTATION"
            child["parent_scope_satisfied"] = True
            child["blocker"] = ""
        parent["children"]["TI-P1d"]["parent_scope_satisfied"] = False
        parent["children"]["TI-P1d"]["blocker"] = (
            "nominal-only evidence cannot satisfy structural S"
        )
        parent["production_state"] = "CHECKED_IMPLEMENTATION"

        with self.assertRaisesRegex(
            SubclaimError,
            "parent promoted",
        ):
            validate_status(mutant)

    def test_failed_parent_requires_failed_child(self):
        mutant = copy.deepcopy(self.document)
        parent = mutant["parents"]["TI-P5C"]
        parent["production_state"] = "FAILED"
        for child in parent["children"].values():
            if child["production_state"] == "FAILED":
                child["production_state"] = "BLOCKED"
        with self.assertRaisesRegex(
            SubclaimError,
            "FAILED parent has no FAILED child",
        ):
            validate_status(mutant)

    def test_cross_ledger_overpromotion_is_rejected(self):
        ledger = CLAIM_LEDGER_PATH.read_text(encoding="utf-8")
        ledger = ledger.replace(
            "production INCONCLUSIVE (conjunctive parent; checked subset:",
            "production CHECKED_IMPLEMENTATION (conjunctive parent; checked subset:",
        )
        with self.assertRaisesRegex(
            SubclaimError,
            "disagrees with canonical parent",
        ):
            validate_claim_ledger_alignment(self.document, ledger)


if __name__ == "__main__":
    unittest.main()
