"""Controls for the transformed-stack result-boundary certificate (TI-P6T)."""

import dataclasses
import unittest

from .core import CallCert, DispatchKey
from .interception import SiteMode
from .interception_examples import canonical_site_only_counterexample
from .interception_machine import (
    HandlerProgram,
    MachineSpec,
    ReturnType,
    build_event,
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

    def spec(self, cert, result_type, transform=None, mode=SiteMode.PROVEN):
        return MachineSpec(
            source_world=self.example.world,
            target_world=self.example.world,
            site_cert=cert,
            exact_call=self.expr_call,
            target_receiver="Builder",
            program=HandlerProgram((ReturnType(result_type),)),
            site_mode=mode,
            transform=transform,
        )

    def event(self, *args, **kwargs):
        built = build_event(self.spec(*args, **kwargs))
        self.assertTrue(built.ok, built.reasons)
        return built.event

    def mapped_outer(self):
        return self.event(
            self.example.exposed_cert,
            "BoxExprId",
            self.example.arm_transform,
        )

    def test_mapped_outer_accepts_plain_inner_return_to_proceed(self):
        outer = self.mapped_outer()
        inner = self.event(self.expr_site, "ExprId")
        result = check_transformed_stack_boundaries((outer, inner))
        self.assertTrue(result.ok, result.reasons)
        self.assertEqual(inner.site.result, outer.source.result)
        self.assertTrue(
            transformed_stack_outer_result_safe((outer, inner), "BoxExprId")
        )
        # The untransformed Proceed return cannot be exported directly as the
        # outer mapped handler result.
        self.assertFalse(
            transformed_stack_outer_result_safe((outer, inner), "ExprId")
        )

    def test_inner_mapping_cannot_be_a_proven_child_of_the_source_arm(self):
        built = build_event(
            self.spec(
                self.expr_site,
                "BoxExprId",
                self.example.arm_transform,
            )
        )
        self.assertFalse(built.ok)
        self.assertIn("RESULT_WIDENING", built.reasons)

    def test_forged_proven_mapped_child_is_rejected_on_every_channel(self):
        outer = self.mapped_outer()
        checked_child = self.event(
            self.expr_site,
            "BoxExprId",
            self.example.arm_transform,
            SiteMode.CHECKED,
        )
        result = check_transformed_stack_boundaries((outer, checked_child))
        self.assertFalse(result.ok)
        self.assertIn("LINK_1_INNER_SITE_NOT_PROVEN", result.reasons)
        self.assertIn(
            "LINK_1_INNER_EXPOSED_OUTSIDE_OUTER_SOURCE_ARM",
            result.reasons,
        )
        self.assertIn("LINK_1_SURFACE_MISMATCH", result.reasons)

        forged = dataclasses.replace(checked_child, mode=SiteMode.PROVEN)
        result = check_transformed_stack_boundaries((outer, forged))
        self.assertIn(
            "FRAME_1_EVENT_PROVEN_RESULT_FACT_MISSING",
            result.reasons,
        )
        self.assertIn(
            "LINK_1_INNER_EXPOSED_OUTSIDE_OUTER_SOURCE_ARM",
            result.reasons,
        )

    def test_three_level_boundary_checks_are_independent(self):
        outer = self.mapped_outer()
        middle = self.event(self.expr_site, "ExprId")
        inner = self.event(self.expr_site, "ExprId")
        self.assertTrue(
            check_transformed_stack_boundaries((outer, middle, inner)).ok
        )

    def test_empty_chain_is_rejected(self):
        result = check_transformed_stack_boundaries(())
        self.assertEqual(result.reasons, ("STACK_EMPTY",))


if __name__ == "__main__":
    unittest.main()
