"""Authored controls for run-record evidence validation. Not executed here."""

import unittest

from .validate_run_record import validate_run_record


def valid_pass():
    return {
        "template_only": False,
        "status": "PASS",
        "probe_id": "P04",
        "evidence_layer": "python-reference-model",
        "revision": "0123456789abcdef",
        "dirty_diff_identity": "clean",
        "tool_versions": {"python": "3.13.0"},
        "command": "python3 -m unittest model.test_incremental_model",
        "working_directory": "/tmp/telos/research/paper/probes",
        "started_at": "2026-11-14T10:00:00+03:00",
        "finished_at": "2026-11-14T10:00:01+03:00",
        "exit_status": 0,
        "selected_test_names": ["test_a", "test_b"],
        "selected_test_count": 2,
        "seed": None,
        "finite_bounds": {"cases": 8},
        "negative_controls": ["result-widening"],
        "raw_artifacts": ["/tmp/evidence/P04/stdout.txt"],
        "scope_limitations": ["reference model only"],
        "reason": "All declared controls passed.",
    }


class EvidenceRecordTests(unittest.TestCase):
    def test_complete_pass_record_is_valid(self):
        self.assertEqual(validate_run_record(valid_pass()), ())

    def test_zero_test_pass_is_invalid(self):
        record = valid_pass()
        record["selected_test_names"] = []
        record["selected_test_count"] = 0
        errors = validate_run_record(record)
        self.assertIn("zero-test execution cannot be PASS", errors)

    def test_exit_only_pass_without_raw_artifact_is_invalid(self):
        record = valid_pass()
        record["raw_artifacts"] = []
        errors = validate_run_record(record)
        self.assertIn(
            "executed record requires at least one preserved raw_artifact",
            errors,
        )

    def test_nonzero_exit_cannot_be_pass(self):
        record = valid_pass()
        record["exit_status"] = 1
        self.assertIn(
            "PASS requires exit_status == 0",
            validate_run_record(record),
        )

    def test_template_not_run_record_remains_valid(self):
        record = {
            "template_only": True,
            "status": "NOT_RUN",
            "probe_id": None,
            "evidence_layer": None,
            "revision": None,
            "dirty_diff_identity": None,
            "tool_versions": {},
            "command": None,
            "working_directory": None,
            "started_at": None,
            "finished_at": None,
            "exit_status": None,
            "selected_test_names": [],
            "selected_test_count": None,
            "seed": None,
            "finite_bounds": None,
            "negative_controls": [],
            "raw_artifacts": [],
            "scope_limitations": [],
            "reason": "No execution has taken place.",
        }
        self.assertEqual(validate_run_record(record), ())

    def test_blocked_record_requires_reason(self):
        record = {
            "template_only": False,
            "status": "BLOCKED",
            "probe_id": "P12",
            "evidence_layer": "production-artifact",
            "reason": "",
        }
        self.assertIn(
            "BLOCKED record requires a concrete reason",
            validate_run_record(record),
        )

    def test_timestamp_order_is_checked(self):
        record = valid_pass()
        record["started_at"] = "2026-11-14T10:00:02+03:00"
        record["finished_at"] = "2026-11-14T10:00:01+03:00"
        self.assertIn(
            "finished_at precedes started_at",
            validate_run_record(record),
        )


if __name__ == "__main__":
    unittest.main()
