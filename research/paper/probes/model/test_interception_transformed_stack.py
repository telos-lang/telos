"""Authored controls for transformed result-only stack boundary correspondence.

Status: AUTHORED_NOT_RUN / UNCHECKED. No execution evidence is implied.
"""

import unittest

from .core import CallCert, DispatchKey
from .interception_examples import canonical_site_only_counterexample
from .interception_machine import (
    HandlerProgram,
    MachineSpec,
    ReturnType,
    build_machine_context,
)
from .interception_transformed_stack import (
    check_transformed_stack_boundaries,
    transformed_stack_outer_result_safe,
)


class TransformedStackBoundaryTests(unittest.TestCase):
    def setUp(self):
        self.example = canonical_site_only_counterexample()
        self.expr_call = DispatchKey("Builder", "add", ("Expr",))
        self.expr_site = CallCert(
            receiver_bound="Builder",
            selector="add",
            argument_bounds=("Expr",),
            result_bound="ExprId",
        )

    def context(self, cert, result_type, mapping=None):
        spec = MachineSpec(
            source_world=self.example.world,
            target_world=self.example.world,
            site_cert=cert,
            exact_call=self.expr_call,
            target_receiver="Builder",
            program=HandlerProgram((ReturnType(result_type),)),
            result_mapping=mapping,
        )
        built = build_machine_context(spec)
        self.assertTrue(built.ok, built.reasons)
        self.assertIsNotNone(built.context)
        return built.context

    def test_mapped_outer_accepts_ordinary_inner_return_to_proceed(self):
        outer = self.context(
            self.example.cert,
            "BoxExprId",
            self.example.mapping,
        )
        inner = self.context(self.expr_site, "ExprId")
        result = check_transformed_stack_boundaries((outer, inner))
        self.assertTrue(result.ok, result.reasons)
        self.assertTrue(
            transformed_stack_outer_result_safe(
                (outer, inner), "BoxExprId"
            )
        )
        # The untransformed Proceed return cannot be exported directly
        # as the outer mapped handler result.
        self.assertFalse(
            transformed_stack_outer_result_safe(
                (outer, inner), "ExprId"
            )
        )

    def test_inner_mapping_must_not_escape_outer_source_arm(self):
        outer = self.context(
            self.example.cert,
            "BoxExprId",
            self.example.mapping,
        )
        inner = self.context(
            self.expr_site,
            "BoxExprId",
            self.example.mapping,
        )
        result = check_transformed_stack_boundaries((outer, inner))
        self.assertFalse(result.ok)
        self.assertIn(
            "LINK_1_INNER_OUTPUT_OUTSIDE_OUTER_ARM",
            result.reasons,
        )
        self.assertIn(
            "LINK_1_INNER_HANDLER_OUTSIDE_OUTER_ARM",
            result.reasons,
        )

    def test_three_level_boundary_checks_are_independent(self):
        outer = self.context(
            self.example.cert, "BoxExprId", self.example.mapping
        )
        middle = self.context(self.expr_site, "ExprId")
        inner = self.context(self.expr_site, "ExprId")
        self.assertTrue(
            check_transformed_stack_boundaries(
                (outer, middle, inner)
            ).ok
        )

    def test_empty_chain_is_rejected(self):
        result = check_transformed_stack_boundaries(())
        self.assertEqual(result.reasons, ("STACK_EMPTY",))


if __name__ == "__main__":
    unittest.main()
