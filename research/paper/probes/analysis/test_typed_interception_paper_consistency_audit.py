import json
import unittest

from .typed_interception_paper_consistency_audit import audit_documents


GOOD_MANIFEST = json.dumps(
    {
        "schema_version": 3,
        "calls": {
            "call": {
                "site": {},
                "site_mode": "proven",
                "exposed_arm": {},
                "source_arm": {},
                "transform": None,
            }
        },
    }
)
GOOD_TRACE = json.dumps({"schema_version": 3, "events": []})
GOOD_CONTRACT = """
The current schema version 3 contract forbids a source-preselection event.
Finality has **no mediation semantics**.
"""
GOOD_ARCH = """
TI-P2 Exposed-arm transformation: mapped selection.
finality constrains inheritance/replacement only.
"""


class PaperConsistencyAuditTests(unittest.TestCase):
    def test_ratified_documents_pass(self):
        result = audit_documents(
            manifest_template=GOOD_MANIFEST,
            trace_template=GOOD_TRACE,
            trace_contract=GOOD_CONTRACT,
            proof_architecture=GOOD_ARCH,
        )
        self.assertFalse(result.reasons)

    def test_schema2_rekey_and_bypass_language_is_rejected(self):
        stale_manifest = json.dumps(
            {
                "schema_version": 2,
                "calls": {"call": {"rekey_arm": {}, "arm": {}}},
            }
        )
        result = audit_documents(
            manifest_template=stale_manifest,
            trace_template=json.dumps({"schema_version": 2}),
            trace_contract=(
                "The manifest and trace use schema version 2. "
                "Required exactly once for a non-final mapped handler. "
                "target-final routes bypass interception. "
                "handler_result_bound = RekeyArm.Result"
            ),
            proof_architecture=(
                "TI-P2 Arm-rekey result: old. "
                "TI-P10 Finality:** target-final routes bypass interception. "
                "returns Rekey<Arm,T>::Result"
            ),
        )
        self.assertIn(
            "EVIDENCE_TEMPLATES_NOT_RATIFIED_SCHEMA3",
            result.reasons,
        )
        self.assertIn(
            "TRACE_CONTRACT_STILL_PRE_RATIFICATION",
            result.reasons,
        )
        self.assertIn(
            "PROOF_ARCHITECTURE_STILL_PRE_RATIFICATION",
            result.reasons,
        )


if __name__ == "__main__":
    unittest.main()
