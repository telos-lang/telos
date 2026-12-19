"""Synthetic acceptance-envelope tests; no production qualification is asserted."""
import copy
import hashlib
import json
import tempfile
import unittest
from pathlib import Path

from validate_release_gate import MANDATORY_OBLIGATIONS, validate_manifest


class ReleaseGateTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.evidence = self.record("synthetic.txt", b"synthetic test evidence")
        self.snapshot = {
            "id": "test", "head": "a" * 40, "toolchain": "synthetic",
            **{k: self.evidence for k in (
                "inputs", "specifications", "corpus", "configuration",
                "compiler", "vm", "universe",
            )},
        }
        self.run = {
            "id": "run", "snapshot_id": "test", "argv": ["synthetic"],
            "cwd": ".", "configuration": self.evidence, "exit_code": 0,
            "outcome": "Completed", "evidence": [self.evidence],
        }
        self.data = self.envelope("G8", sorted(MANDATORY_OBLIGATIONS))
        for i in range(8):
            gate = f"G{i}"
            record = self.record(f"{gate}.json", json.dumps(
                self.envelope(gate, ["synthetic"])).encode())
            self.data["prerequisites"].append({
                "gate": gate, "status": "Pass", "manifest": record,
            })

    def record(self, name, content):
        (self.root / name).write_bytes(content)
        return {"path": name, "sha256": hashlib.sha256(content).hexdigest()}

    def envelope(self, gate, ids):
        return {
            "schema_version": 1, "gate": gate, "status": "Pass",
            "primary_snapshot": "test", "snapshots": [copy.deepcopy(self.snapshot)],
            "runs": [copy.deepcopy(self.run)], "comparisons": [],
            "rollback_boundary": "synthetic only", "prerequisites": [],
            "obligations": [{
                "id": ident, "owner_spec": "43", "invariants": ["ST-I01"],
                "mandatory": True, "evidence_class": "physical",
                "criterion": "synthetic", "status": "Pass",
                "run_ids": ["run"], "actual": "synthetic",
            } for ident in ids],
        }

    def validate(self):
        path = self.root / "G8.json"
        path.write_text(json.dumps(self.data), encoding="utf-8")
        return validate_manifest(path, self.root)

    def rejects(self, message):
        errors = self.validate()
        self.assertTrue(any(message in error for error in errors), errors)

    def test_live_schema_inventory(self):
        from validate_release_gate import check_schemas
        self.assertEqual(check_schemas(), [])

    def test_structural_acceptance(self):
        self.assertEqual(self.validate(), [])

    def test_missing_mandatory(self):
        self.data["obligations"] = [
            o for o in self.data["obligations"] if o["id"] != "P01"]
        self.rejects("missing mandatory obligation: P01")

    def test_skipped_run(self):
        self.data["runs"][0]["outcome"] = "Skipped"
        self.rejects("Pass backed by unsuccessful run")

    def test_optional_mandatory(self):
        self.data["obligations"][0]["mandatory"] = False
        self.rejects("marked optional")

    def test_duplicate_run(self):
        self.data["runs"].append(copy.deepcopy(self.run))
        self.rejects("duplicate run")

    def test_dangling_run(self):
        self.data["obligations"][0]["run_ids"] = ["missing"]
        self.rejects("unknown run missing")

    def test_hash_drift(self):
        (self.root / "synthetic.txt").write_text("changed")
        self.rejects("SHA-256 mismatch")

    def test_missing_prerequisite(self):
        self.data["prerequisites"].pop()
        self.rejects("missing prerequisite: G7")

    def test_missing_provenance(self):
        del self.data["snapshots"][0]["vm"]
        self.rejects("snapshot lacks vm provenance")

    def test_schema_mismatch(self):
        self.data["schema_version"] = 2
        self.rejects("schema_version")

    def test_nonzero_exit(self):
        self.data["runs"][0]["exit_code"] = 101
        self.rejects("Pass backed by unsuccessful run")


if __name__ == "__main__":
    unittest.main()
