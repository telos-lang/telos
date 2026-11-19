"""Adversarial controls for structural promised-surface proxy selection."""

import unittest

from .interception_structural_surface import (
    HiddenTarget,
    StructuralSurface,
    SurfaceArm,
    TypeHierarchy,
    proceed_select_target,
    select_intercepted_arm,
    unsafe_select_initial_arm_from_hidden_target,
)


class StructuralPromisedSurfaceTests(unittest.TestCase):
    def setUp(self):
        self.hierarchy = TypeHierarchy(
            (
                ("Expr", "Node"),
                ("SpecialExpr", "Expr"),
                ("ExprId", "Result"),
                ("SpecialExprId", "ExprId"),
            )
        )
        self.node = SurfaceArm(
            "surface-node",
            "add",
            "Node",
            "Result",
        )
        self.expr = SurfaceArm(
            "surface-expr",
            "add",
            "Expr",
            "ExprId",
        )
        self.hidden_special = SurfaceArm(
            "hidden-special",
            "add",
            "SpecialExpr",
            "SpecialExprId",
        )
        self.surface = StructuralSurface(
            "structural Builder surface",
            (self.node, self.expr),
        )
        self.target = HiddenTarget(
            "BuilderImpl",
            (self.node, self.expr, self.hidden_special),
        )

    def test_initial_selection_is_bounded_by_structural_surface(self):
        selected = select_intercepted_arm(
            self.hierarchy,
            self.surface,
            selector="add",
            argument_type="SpecialExpr",
        )
        self.assertIsNotNone(selected.arm)
        self.assertEqual(selected.arm.arm_id, "surface-expr")

    def test_hidden_target_more_specific_extra_is_not_initial_interception_arm(self):
        surface = select_intercepted_arm(
            self.hierarchy,
            self.surface,
            selector="add",
            argument_type="SpecialExpr",
        )
        target_mutant = unsafe_select_initial_arm_from_hidden_target(
            self.hierarchy,
            self.target,
            selector="add",
            argument_type="SpecialExpr",
        )

        self.assertEqual(surface.arm.arm_id, "surface-expr")
        self.assertEqual(target_mutant.arm.arm_id, "hidden-special")
        self.assertNotEqual(
            surface.arm.arm_id,
            target_mutant.arm.arm_id,
        )

    def test_proceed_may_freshly_select_hidden_target_specialization(self):
        initial = select_intercepted_arm(
            self.hierarchy,
            self.surface,
            selector="add",
            argument_type="SpecialExpr",
        )
        proceeded = proceed_select_target(
            self.hierarchy,
            initial.arm,
            self.target,
            argument_type="SpecialExpr",
        )

        self.assertIsNotNone(proceeded.arm)
        self.assertEqual(proceeded.arm.arm_id, "hidden-special")
        self.assertTrue(
            self.hierarchy.is_subtype(
                proceeded.arm.result,
                initial.arm.result,
            )
        )

    def test_hidden_extra_result_widening_is_rejected_by_proceed_contract(self):
        bad_extra = SurfaceArm(
            "hidden-special-bad",
            "add",
            "SpecialExpr",
            "Result",
        )
        bad_target = HiddenTarget(
            "BuilderImplBad",
            (self.node, self.expr, bad_extra),
        )
        initial = select_intercepted_arm(
            self.hierarchy,
            self.surface,
            selector="add",
            argument_type="SpecialExpr",
        )

        proceeded = proceed_select_target(
            self.hierarchy,
            initial.arm,
            bad_target,
            argument_type="SpecialExpr",
        )

        self.assertIsNone(proceeded.arm)
        self.assertEqual(
            proceeded.reasons,
            ("PROCEED_TARGET_RESULT_WIDENS_SOURCE_ARM",),
        )

    def test_surface_without_hidden_extra_is_observationally_same_for_initial_selection(self):
        target_without_extra = HiddenTarget(
            "BuilderImplPlain",
            (self.node, self.expr),
        )
        first = select_intercepted_arm(
            self.hierarchy,
            self.surface,
            selector="add",
            argument_type="SpecialExpr",
        )
        second = select_intercepted_arm(
            self.hierarchy,
            self.surface,
            selector="add",
            argument_type="SpecialExpr",
        )

        self.assertEqual(first, second)
        self.assertNotEqual(
            target_without_extra.arms,
            self.target.arms,
        )

    def test_hidden_target_extra_selector_outside_surface_cannot_create_initial_route(self):
        hidden_only = SurfaceArm(
            "hidden-audit",
            "audit",
            "Node",
            "Result",
        )
        target = HiddenTarget(
            "BuilderImplAudit",
            self.target.arms + (hidden_only,),
        )

        surface = select_intercepted_arm(
            self.hierarchy,
            self.surface,
            selector="audit",
            argument_type="Expr",
        )
        target_mutant = unsafe_select_initial_arm_from_hidden_target(
            self.hierarchy,
            target,
            selector="audit",
            argument_type="Expr",
        )

        self.assertIsNone(surface.arm)
        self.assertEqual(surface.reasons, ("MISS",))
        self.assertEqual(target_mutant.arm.arm_id, "hidden-audit")


if __name__ == "__main__":
    unittest.main()
