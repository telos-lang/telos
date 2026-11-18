"""Operational controls for transformed stacks (TI-P6T, PROXY-STACK-MAPPED)."""

import unittest

from .core import CallCert, DispatchKey
from .interception_examples import canonical_site_only_counterexample
from .interception_machine import (
    DeliveredState,
    HandlerProgram,
    MachineSpec,
    Proceed,
    ReturnLast,
    ReturnType,
)
from .interception_transformed_stack_machine import (
    run_transformed_stack_to_terminal,
)


class TransformedStackMachineTests(unittest.TestCase):
    def setUp(self):
        self.example = canonical_site_only_counterexample()
        self.expr_call = DispatchKey("Builder", "add", ("Expr",))
        self.expr_site = CallCert(
            receiver_bound="Builder",
            selector="add",
            argument_bounds=("Expr",),
            result_bound="ExprId",
        )

    def spec(
        self,
        cert,
        instructions,
        transform=None,
        *,
        source_world=None,
        target_world=None,
    ):
        return MachineSpec(
            source_world=source_world or self.example.world,
            target_world=target_world or self.example.world,
            site_cert=cert,
            exact_call=self.expr_call,
            target_receiver="Builder",
            program=HandlerProgram(tuple(instructions)),
            transform=transform,
        )

    def mapped_outer(self, instructions):
        return self.spec(
            self.example.exposed_cert,
            instructions,
            self.example.arm_transform,
        )

    def test_mapped_outer_transforms_after_plain_child_unwind(self):
        run = run_transformed_stack_to_terminal(
            (
                self.mapped_outer((Proceed(), ReturnType("BoxExprId"))),
                self.spec(self.expr_site, (Proceed(), ReturnLast())),
            )
        )

        self.assertEqual(run.refused, ())
        self.assertTrue(run.invariant_holds)
        self.assertIsInstance(run.terminal.active, DeliveredState)
        self.assertEqual(run.terminal.active.result, "BoxExprId")
        self.assertEqual(
            run.events,
            (
                "interception_enter",
                "stack_proceed_enter_inner",
                "interception_enter",
                "proceed_select",
                "target_return",
                "handler_return_last",
                "deliver_proven",
                "stack_return_to_outer_handler",
                "handler_return",
                "deliver_proven",
            ),
        )

    def test_mapped_outer_cannot_export_raw_proceed_result_with_return_last(self):
        run = run_transformed_stack_to_terminal(
            (
                self.mapped_outer((Proceed(), ReturnLast())),
                self.spec(self.expr_site, (Proceed(), ReturnLast())),
            )
        )
        self.assertIsNone(run.terminal)
        self.assertIn(
            "TSTACK_STACK_LAYER_0_HANDLER_RETURN_LAST_EXCEEDS_HANDLER_BOUND",
            run.refused,
        )

    def test_child_mapping_cannot_widen_enclosing_proceed_result(self):
        mapped_child = self.spec(
            self.expr_site,
            (ReturnType("BoxExprId"),),
            self.example.arm_transform,
        )
        run = run_transformed_stack_to_terminal(
            (
                self.mapped_outer((Proceed(), ReturnType("BoxExprId"))),
                mapped_child,
            )
        )
        self.assertIsNone(run.terminal)
        self.assertIn(
            "TSTACK_STACK_TARGET_IS_NOT_INNER_EXPOSED_SURFACE",
            run.refused,
        )

        # Pointing the outer proxy at the child's exposed surface instead
        # fails PROXY-TARGET-PROOF: that surface widens the source arm.
        boxed = self.example.surface.exposed_world
        retargeted = run_transformed_stack_to_terminal(
            (
                self.spec(
                    self.example.exposed_cert,
                    (Proceed(), ReturnType("BoxExprId")),
                    self.example.arm_transform,
                    target_world=boxed,
                ),
                mapped_child,
            )
        )
        self.assertIn(
            "TSTACK_MACHINE_TARGET_PROOF_FAILED:PROCEED_TARGET_RESULT_WIDENS_ARM",
            retargeted.refused,
        )

    def test_outer_layer_sees_transformer_only_through_exposed_surface(self):
        boxed = self.example.surface.exposed_world
        outer = self.spec(
            self.example.exposed_cert,
            (Proceed(), ReturnLast()),
            source_world=boxed,
            target_world=boxed,
        )
        inner = self.spec(
            CallCert("Builder", "add", ("Expr",), "BoxExprId"),
            (Proceed(), ReturnType("BoxExprId")),
            self.example.arm_transform,
        )
        run = run_transformed_stack_to_terminal((outer, inner))

        self.assertEqual(run.refused, ())
        self.assertTrue(run.invariant_holds)
        outer_event, inner_event = run.terminal.events
        self.assertEqual(outer_event.source.result, "BoxExprId")
        self.assertEqual(inner_event.site.result, "BoxExprId")
        self.assertEqual(inner_event.source.result, "ExprId")
        self.assertEqual(run.terminal.active.result, "BoxExprId")

    def test_three_layers_unwind_before_outer_mapping_is_applied(self):
        run = run_transformed_stack_to_terminal(
            (
                self.mapped_outer((Proceed(), ReturnType("BoxExprId"))),
                self.spec(self.expr_site, (Proceed(), ReturnLast())),
                self.spec(self.expr_site, (Proceed(), ReturnLast())),
            )
        )

        self.assertTrue(run.invariant_holds)
        self.assertIsInstance(run.terminal.active, DeliveredState)
        self.assertEqual(run.terminal.active.result, "BoxExprId")
        self.assertEqual(run.events.count("stack_proceed_enter_inner"), 2)
        self.assertEqual(run.events.count("stack_return_to_outer_handler"), 2)


if __name__ == "__main__":
    unittest.main()
