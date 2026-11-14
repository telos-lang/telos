"""Authored dynamic-result boundary controls. Intentionally not executed here."""

import unittest

from .dynamic_boundary import (
    BoundaryKind,
    BoundaryPolicy,
    BoundaryVerdict,
    DynamicBoundary,
    check_dynamic_result,
    trust_boundary_record,
)
from .machine import Value
from .scenarios import paper_graph


class DynamicBoundaryTests(unittest.TestCase):
    def test_checked_boundary_accepts_subtype_result(self):
        graph = paper_graph()
        boundary = DynamicBoundary(
            "native-description",
            BoundaryKind.NATIVE,
            "Text",
        )
        result = check_dynamic_result(
            graph,
            boundary,
            Value("DogText", "ok"),
        )
        self.assertEqual(result.verdict, BoundaryVerdict.CHECKED_ACCEPT)
        self.assertTrue(result.typed_code_may_resume)
        self.assertTrue(result.theorem_covered)
        self.assertIsNotNone(result.decision)
        assert result.decision is not None
        self.assertTrue(result.decision.accepted)

    def test_checked_boundary_rejects_wrong_dynamic_result_before_typed_resume(self):
        graph = paper_graph()
        boundary = DynamicBoundary(
            "reflective-description",
            BoundaryKind.REFLECTIVE,
            "Text",
        )
        result = check_dynamic_result(
            graph,
            boundary,
            Value("Socket", "wrong"),
        )
        self.assertEqual(result.verdict, BoundaryVerdict.CHECKED_REJECT)
        self.assertFalse(result.typed_code_may_resume)
        self.assertTrue(result.theorem_covered)
        self.assertIsNotNone(result.decision)
        assert result.decision is not None
        self.assertFalse(result.decision.accepted)
        self.assertIn(
            "DYNAMIC_RESULT_MISMATCH",
            result.decision.reasons,
        )

    def test_unknown_runtime_tag_is_rejected_at_checked_boundary(self):
        graph = paper_graph()
        boundary = DynamicBoundary(
            "foreign-description",
            BoundaryKind.FOREIGN_CALLBACK,
            "Text",
        )
        result = check_dynamic_result(
            graph,
            boundary,
            Value("ForgedTag", "wrong"),
        )
        self.assertEqual(result.verdict, BoundaryVerdict.CHECKED_REJECT)
        self.assertFalse(result.typed_code_may_resume)

    def test_trusted_boundary_is_not_reported_as_checked_success(self):
        graph = paper_graph()
        boundary = DynamicBoundary(
            "trusted-native-description",
            BoundaryKind.NATIVE,
            "Text",
            BoundaryPolicy.TRUSTED,
        )
        result = check_dynamic_result(
            graph,
            boundary,
            Value("Socket", "unchecked"),
        )
        self.assertEqual(result.verdict, BoundaryVerdict.TRUSTED_UNCHECKED)
        self.assertTrue(result.typed_code_may_resume)
        self.assertFalse(result.theorem_covered)
        self.assertIsNone(result.decision)

    def test_trust_table_records_checked_and_unchecked_facts(self):
        checked = trust_boundary_record(
            DynamicBoundary(
                "serialized",
                BoundaryKind.SERIALIZED_EXECUTABLE,
                "Text",
            )
        )
        trusted = trust_boundary_record(
            DynamicBoundary(
                "native",
                BoundaryKind.NATIVE,
                "Text",
                BoundaryPolicy.TRUSTED,
            )
        )

        self.assertIn(
            "runtime result tag is a subtype of promised type",
            checked.checked_facts,
        )
        self.assertEqual(trusted.checked_facts, ())
        self.assertIn(
            "producer returns a value satisfying the promised type",
            trusted.unchecked_assumptions,
        )


if __name__ == "__main__":
    unittest.main()
