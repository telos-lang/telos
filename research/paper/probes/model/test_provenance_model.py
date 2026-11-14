"""Authored toy-compiler obligation provenance controls. Not executed here."""

import unittest
from dataclasses import replace

from .provenance import audit_body_provenance, extract_send_origins
from .scenarios import build_paper_scenario


class ProvenanceModelTests(unittest.TestCase):
    def test_old_caller_has_two_distinct_send_origins(self):
        scenario = build_paper_scenario()
        origins = extract_send_origins(scenario.old_caller)
        self.assertEqual(len(origins), 2)
        self.assertEqual(
            tuple(origin.expression_path for origin in origins),
            ("root.bound", "root.body"),
        )
        self.assertNotEqual(origins[0].cert_id, origins[1].cert_id)

    def test_compiler_generated_body_retains_every_send_certificate(self):
        scenario = build_paper_scenario()
        audit = audit_body_provenance(scenario.old_caller)
        self.assertTrue(audit.complete_for_source_sends)
        self.assertEqual(audit.missing_dependencies, ())

    def test_stripped_body_dependency_is_reported_at_exact_origin(self):
        scenario = build_paper_scenario()
        body = replace(
            scenario.old_caller,
            dependencies=scenario.old_caller.dependencies[1:],
        )
        audit = audit_body_provenance(body)
        self.assertFalse(audit.complete_for_source_sends)
        self.assertEqual(len(audit.missing_dependencies), 1)
        missing = audit.missing_dependencies[0]
        origin = next(
            row for row in audit.origins if row.dependency == missing
        )
        self.assertEqual(origin.expression_path, "root.bound")

    def test_extra_optimization_dependency_is_not_misclassified_as_source_send(self):
        scenario = build_paper_scenario()
        extra = object()
        body = replace(
            scenario.old_caller,
            dependencies=scenario.old_caller.dependencies + (extra,),
        )
        audit = audit_body_provenance(body)
        self.assertTrue(audit.complete_for_source_sends)
        self.assertEqual(
            audit.retained_dependencies_without_send_origin,
            (extra,),
        )


if __name__ == "__main__":
    unittest.main()
