"""TDR registry and synthetic acceptance-envelope tests."""
import copy
import hashlib
import json
import shutil
import tempfile
import unittest
from pathlib import Path

from validate_release_gate import MANDATORY_OBLIGATIONS, check_tdr_links, validate_manifest


class TDRRegistryTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.directory = self.root / "docs/decisions"
        self.directory.mkdir(parents=True)
        self.readme = self.directory / "README.md"
        self.readme.write_text(
            "# Records\n\n## Decisions\n\n"
            "| Record | Decision | Status | Question answered |\n"
            "| --- | --- | --- | --- |\n",
            encoding="utf-8",
        )

    def add_record(self, number, status="Accepted"):
        ident = f"TDR-{number:04d}"
        path = self.directory / f"{number:04d}-sample.md"
        with self.readme.open("a", encoding="utf-8") as stream:
            stream.write(f"| [{ident}](./{path.name}) | Sample | {status} | What changes? |\n")
        path.write_text(f'''---
id: {ident}
title: "Sample"
status: {status.lower()}
basis: existing-rule
recorded: "2026-12-31"
updated: "2027-01-01"
summary: "Keep the result."
topics: ["language"]
authority: ["../spec/rule.md"]
related: []
evidence_revision: "abcdef123"
---

# {ident} — Sample

## Decision
## Context
## Rules
## Examples
```telos
## Example text
[example](./missing-example.md)
```
## Rationale and alternatives
## Consequences
## Evidence and limits
## History
## References
''', encoding="utf-8")
        return path

    def rejects(self, message):
        errors = check_tdr_links(self.root)
        self.assertTrue(any(message in error for error in errors), errors)

    def test_live_registry(self):
        self.assertEqual(check_tdr_links(), [])

    def test_current_records_are_self_contained(self):
        source = Path(__file__).resolve().parents[1] / "docs/decisions"
        for path in source.glob("*.md"):
            shutil.copyfile(path, self.directory / path.name)
        self.assertEqual(check_tdr_links(self.root), [])

    def test_fresh_series_without_archive_and_next_number(self):
        self.add_record(1, "Retired")
        self.assertEqual(check_tdr_links(self.root), [])
        self.add_record(2)
        self.assertEqual(check_tdr_links(self.root), [])

    def test_missing_and_empty_registry(self):
        self.rejects("empty TDR registry")
        self.readme.unlink()
        self.rejects("missing TDR registry")

    def test_first_number_and_gap(self):
        self.add_record(2)
        self.rejects("expected TDR-0001")
        self.add_record(4)
        self.rejects("expected TDR-0002")

    def test_duplicate_and_mismatched_filename(self):
        self.add_record(1)
        self.add_record(1)
        self.rejects("duplicate TDR registration")
        self.readme.write_text(self.readme.read_text().replace("TDR-0001", "TDR-0002"))
        self.rejects("mismatched filename")

    def test_citation_outside_table_cannot_register_file(self):
        self.add_record(1)
        self.readme.write_text(self.readme.read_text().replace("## Decisions", "## References"))
        self.rejects("unregistered TDR file")

    def test_missing_file_and_broken_local_link(self):
        path = self.add_record(1)
        with path.open("a") as stream:
            stream.write("[another record](./0002-absent.md)\n")
        self.rejects("0002-absent.md")
        path.unlink()
        self.rejects("broken TDR link in README.md")

    def test_link_to_existing_record_with_wrong_id(self):
        path = self.add_record(1)
        self.add_record(2)
        with path.open("a") as stream:
            stream.write("[TDR-0002](./0001-sample.md#rules)\n")
        self.rejects("points to a different record")

    def test_record_agrees_with_registry_and_template(self):
        path = self.add_record(1)
        original = path.read_text()
        for old, new, error in [
            ("---\n", "", "missing or unterminated frontmatter"),
            ("id: TDR-0001", "id: TDR-0002", "frontmatter id"),
            ('title: "Sample"', 'title: "Other"', "frontmatter title"),
            ("status: accepted", "status: retired", "frontmatter status"),
            ("basis: existing-rule", "basis: draft", "invalid or missing basis"),
            ("2026-12-31", "2026-13-31", "recorded date"),
            ("2027-01-01", "2025-01-01", "updated predates"),
            ("related: []", 'related: ["TDR-0009"]', "invalid related reference"),
            ("related: []", "related: []\nrelated: []", "duplicate frontmatter key"),
            ("# TDR-0001 — Sample", "# Different", "heading must match"),
            ("## Rules", "## History", "out-of-order sections"),
        ]:
            with self.subTest(error=error):
                path.write_text(original.replace(old, new))
                self.rejects(error)

    def test_superseded_record_must_identify_successor(self):
        path = self.add_record(1, "Superseded")
        self.add_record(2)
        self.rejects("missing superseded_by")
        path.write_text(path.read_text().replace("related: []", 'superseded_by: ["TDR-0002"]'))
        self.assertEqual(check_tdr_links(self.root), [])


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
