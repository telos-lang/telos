"""Authored controls for mapped caller Result representation.

These controls distinguish preservation safety from result-type precision.
They are intentionally not executed in the no-run workstream.
"""

import unittest

from .core import CallCert
from .interception import (
    analyze_transformed_caller_result_representation,
    exact_nominal_caller_result_representatives,
    transformed_static_result_alternatives,
)
from .interception_examples import canonical_site_only_counterexample


class CallerResultRepresentationTests(unittest.TestCase):
    def test_broad_box_result_is_safe_but_not_exact(self):
        example = canonical_site_only_counterexample()
        analysis = analyze_transformed_caller_result_representation(
            example.world,
            example.cert,
            example.mapping,
            "BoxResult",
        )

        self.assertEqual(
            analysis.semantic_bounds,
            ("BoxExprId", "BoxStmtId"),
        )
        self.assertTrue(analysis.sound)
        self.assertFalse(analysis.exact)
        self.assertIn(
            "BoxResult",
            analysis.spurious_types,
        )
        self.assertEqual(
            analysis.uncovered_bounds,
            (),
        )

    def test_safe_broad_caller_result_does_not_change_arm_handler_bound(self):
        example = canonical_site_only_counterexample()
        analysis = analyze_transformed_caller_result_representation(
            example.world,
            example.cert,
            example.mapping,
            "BoxResult",
        )

        self.assertTrue(analysis.sound)
        self.assertIn(
            "BoxExprId",
            analysis.semantic_bounds,
        )
        self.assertNotEqual(
            "BoxResult",
            "BoxExprId",
        )

        # The production caller may expose BoxResult while the Expr-selected
        # handler is still bounded by the arm-indexed BoxExprId.
        self.assertTrue(
            example.graph.is_subtype(
                "BoxExprId",
                analysis.represented_result,
            )
        )

    def test_narrow_expr_site_has_exact_nominal_representation(self):
        example = canonical_site_only_counterexample()
        expr_cert = CallCert(
            receiver_bound="Builder",
            selector="add",
            argument_bounds=("Expr",),
            result_bound="ExprId",
        )
        analysis = analyze_transformed_caller_result_representation(
            example.world,
            expr_cert,
            example.mapping,
            "BoxExprId",
        )

        self.assertEqual(
            analysis.semantic_bounds,
            ("BoxExprId",),
        )
        self.assertTrue(analysis.sound)
        self.assertTrue(analysis.exact)
        self.assertEqual(
            analysis.spurious_types,
            (),
        )

    def test_broad_two_branch_site_has_no_exact_single_nominal_result(self):
        example = canonical_site_only_counterexample()
        alternatives = transformed_static_result_alternatives(
            example.world,
            example.cert,
            example.mapping,
        )

        exact = exact_nominal_caller_result_representatives(
            example.graph,
            alternatives,
        )

        self.assertEqual(exact, ())

    def test_unrelated_nominal_result_is_not_safe(self):
        example = canonical_site_only_counterexample()
        analysis = analyze_transformed_caller_result_representation(
            example.world,
            example.cert,
            example.mapping,
            "Result",
        )

        self.assertFalse(analysis.sound)
        self.assertIn(
            "BoxExprId",
            analysis.uncovered_bounds,
        )
        self.assertIn(
            "BoxStmtId",
            analysis.uncovered_bounds,
        )


if __name__ == "__main__":
    unittest.main()
