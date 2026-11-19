"""Controls for typed-interception multi-phase experiment result records."""

import copy
import json
from pathlib import Path
import unittest

from .validate_typed_interception_experiment_result import (
    ResultError,
    sha256_bytes,
    validate_result,
)


PLAN_PATH = (
    Path(__file__).with_name("future-experiments")
    / "live-handler-override.json"
)


def valid_run_record(revision: str) -> dict:
    return {
        "template_only": False,
        "status": "PASS",
        "probe_id": "typed-interception-live-handler",
        "evidence_layer": "production",
        "revision": revision,
        "dirty_diff_identity": "clean",
        "tool_versions": {"telos": "test-build"},
        "command": "focused live handler experiment",
        "working_directory": "/repo",
        "started_at": "2026-11-19T09:30:00Z",
        "finished_at": "2026-11-19T09:30:01Z",
        "exit_status": 0,
        "selected_test_names": ["live_handler_override"],
        "selected_test_count": 1,
        "seed": None,
        "finite_bounds": None,
        "negative_controls": ["frozen-handler-body"],
        "raw_artifacts": ["trace.json"],
        "scope_limitations": [],
        "reason": ""
    }


def valid_result(plan: dict, plan_digest: str, run_digest: str) -> dict:
    return {
        "schema_version": 1,
        "template_only": False,
        "paper": "typed-interception",
        "scenario_kind": plan["scenario_kind"],
        "claim_ids": plan["claim_ids"],
        "repository_revision": "deadbeef",
        "plan_path": "future-experiments/live-handler-override.json",
        "plan_sha256": plan_digest,
        "run_record_path": "runs/example/run-record.json",
        "run_record_sha256": run_digest,
        "classification": "PASS",
        "steps": [
            {
                "step": step,
                "status": "PASS",
                "evidence": [f"trace:{step}"],
                "notes": ""
            }
            for step in plan["steps"]
        ],
        "required_observations": [
            {
                "observation": observation,
                "observed": True,
                "evidence": [f"trace:{observation}"],
                "notes": ""
            }
            for observation in plan["required_observations"]
        ],
        "forbidden_observations": [
            {
                "observation": observation,
                "observed": False,
                "evidence": [f"trace:no-{observation}"],
                "notes": ""
            }
            for observation in plan["forbidden_observations"]
        ],
        "reason": "",
        "review": {"reviewer": "", "notes": ""}
    }


class ExperimentResultValidatorTests(unittest.TestCase):
    def setUp(self):
        self.plan_bytes = PLAN_PATH.read_bytes()
        self.plan = json.loads(self.plan_bytes)
        self.run = valid_run_record("deadbeef")
        self.run_bytes = json.dumps(
            self.run,
            sort_keys=True,
            separators=(",", ":"),
        ).encode()
        self.plan_digest = sha256_bytes(self.plan_bytes)
        self.run_digest = sha256_bytes(self.run_bytes)
        self.result = valid_result(
            self.plan,
            self.plan_digest,
            self.run_digest,
        )

    def validate(self, result=None, plan=None, run=None):
        result = self.result if result is None else result
        plan = self.plan if plan is None else plan
        run = self.run if run is None else run
        run_bytes = json.dumps(
            run,
            sort_keys=True,
            separators=(",", ":"),
        ).encode()
        return validate_result(
            result,
            plan=plan,
            plan_sha256=self.plan_digest,
            run_record=run,
            run_record_sha256=sha256_bytes(run_bytes),
        )

    def test_complete_pass_result_is_valid(self):
        observations = self.validate()
        self.assertEqual(len(observations), 1)

    def test_pass_missing_required_observation_is_rejected(self):
        mutant = copy.deepcopy(self.result)
        mutant["required_observations"].pop()
        with self.assertRaisesRegex(
            ResultError,
            "identity set mismatch",
        ):
            self.validate(mutant)

    def test_pass_observed_forbidden_event_is_rejected(self):
        mutant = copy.deepcopy(self.result)
        mutant["forbidden_observations"][0]["observed"] = True
        with self.assertRaisesRegex(
            ResultError,
            "PASS observed forbidden",
        ):
            self.validate(mutant)

    def test_pass_step_without_evidence_is_rejected(self):
        mutant = copy.deepcopy(self.result)
        mutant["steps"][0]["evidence"] = []
        with self.assertRaisesRegex(
            ResultError,
            "needs evidence",
        ):
            self.validate(mutant)

    def test_plan_digest_mismatch_is_rejected(self):
        mutant = copy.deepcopy(self.result)
        mutant["plan_sha256"] = "0" * 64
        with self.assertRaisesRegex(
            ResultError,
            "plan_sha256",
        ):
            self.validate(mutant)

    def test_run_record_digest_mismatch_is_rejected(self):
        mutant = copy.deepcopy(self.result)
        mutant["run_record_sha256"] = "0" * 64
        with self.assertRaisesRegex(
            ResultError,
            "run_record_sha256",
        ):
            self.validate(mutant)

    def test_run_record_revision_must_match_result(self):
        run = valid_run_record("different")
        with self.assertRaisesRegex(
            ResultError,
            "repository_revision",
        ):
            self.validate(run=run)

    def test_bound_run_record_must_be_valid(self):
        run = valid_run_record("deadbeef")
        run["selected_test_count"] = 0
        with self.assertRaisesRegex(
            ResultError,
            "bound run record is invalid",
        ):
            self.validate(run=run)

    def test_fail_requires_decisive_negative_and_reason(self):
        mutant = copy.deepcopy(self.result)
        mutant["classification"] = "FAIL"
        mutant["reason"] = "expected negative control fired"
        with self.assertRaisesRegex(
            ResultError,
            "FAIL needs",
        ):
            self.validate(mutant)

        mutant["required_observations"][0]["observed"] = False
        self.validate(mutant)

    def test_inconclusive_cannot_encode_complete_pass_set(self):
        mutant = copy.deepcopy(self.result)
        mutant["classification"] = "INCONCLUSIVE"
        mutant["reason"] = "uncertain"
        with self.assertRaisesRegex(
            ResultError,
            "complete PASS observation set",
        ):
            self.validate(mutant)

    def test_template_result_is_rejected(self):
        mutant = copy.deepcopy(self.result)
        mutant["template_only"] = True
        with self.assertRaisesRegex(
            ResultError,
            "template_only",
        ):
            self.validate(mutant)


if __name__ == "__main__":
    unittest.main()
