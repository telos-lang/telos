"""Authored operational controls for transformed result-only stacks.

Status: AUTHORED_NOT_RUN / UNCHECKED. These are mutation/control sources, not
recorded execution evidence.
"""

import unittest

from .core import CallCert, DispatchKey
from .interception_examples import canonical_site_only_counterexample
from .interception_machine import (
    DoneState,
    HandlerProgram,
    MachineSpec,
    Proceed,
    RejectedState,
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

    def spec(self, cert, instructions, mapping=None):
        return MachineSpec(
            source_world=self.example.world,
            target_world=self.example.world,
            site_cert=cert,
            exact_call=self.expr_call,
            target_receiver="Builder",
            program=HandlerProgram(tuple(instructions)),
            result_mapping=mapping,
        )

    def test_mapped_outer_transforms_after_ordinary_child_unwind(self):
        outer = self.spec(
            self.example.cert,
            (Proceed(), ReturnType("BoxExprId")),
            self.example.mapping,
        )
        inner = self.spec(
            self.expr_site,
            (Proceed(), ReturnLast()),
        )

        run = run_transformed_stack_to_terminal((outer, inner))

        self.assertTrue(run.invariant_holds)
        self.assertIsInstance(run.terminal.active, DoneState)
        self.assertEqual(
            run.terminal.active.result_type,
            "BoxExprId",
        )
        self.assertEqual(
            run.events,
            (
                "interception_enter",
                "transformed_stack_interception_enter",
                "proceed_select",
                "target_return_to_handler",
                "handler_return_last",
                "transformed_stack_return_to_outer_handler",
                "handler_return",
            ),
        )

    def test_mapped_outer_cannot_export_raw_proceed_result_with_return_last(self):
        outer = self.spec(
            self.example.cert,
            (Proceed(), ReturnLast()),
            self.example.mapping,
        )
        inner = self.spec(
            self.expr_site,
            (Proceed(), ReturnLast()),
        )

        run = run_transformed_stack_to_terminal((outer, inner))

        self.assertIsInstance(run.terminal.active, RejectedState)
        self.assertIn(
            "HANDLER_LAST_RESULT_EXCEEDS_BOUND",
            run.terminal.active.reasons,
        )
        self.assertIn(
            "transformed_stack_return_to_outer_handler",
            run.events,
        )

    def test_child_mapping_cannot_widen_enclosing_proceed_result(self):
        outer = self.spec(
            self.example.cert,
            (Proceed(), ReturnType("BoxExprId")),
            self.example.mapping,
        )
        inner = self.spec(
            self.expr_site,
            (ReturnType("BoxExprId"),),
            self.example.mapping,
        )

        run = run_transformed_stack_to_terminal((outer, inner))

        self.assertIsInstance(run.terminal.active, RejectedState)
        self.assertIn(
            "TSTACK_LINK_1_INNER_OUTPUT_OUTSIDE_OUTER_ARM",
            run.terminal.active.reasons,
        )
        self.assertIn(
            "TSTACK_LINK_1_INNER_HANDLER_OUTSIDE_OUTER_ARM",
            run.terminal.active.reasons,
        )

    def test_three_layers_unwind_before_outer_mapping_is_applied(self):
        outer = self.spec(
            self.example.cert,
            (Proceed(), ReturnType("BoxExprId")),
            self.example.mapping,
        )
        middle = self.spec(
            self.expr_site,
            (Proceed(), ReturnLast()),
        )
        inner = self.spec(
            self.expr_site,
            (Proceed(), ReturnLast()),
        )

        run = run_transformed_stack_to_terminal(
            (outer, middle, inner)
        )

        self.assertTrue(run.invariant_holds)
        self.assertIsInstance(run.terminal.active, DoneState)
        self.assertEqual(
            run.terminal.active.result_type,
            "BoxExprId",
        )
        self.assertEqual(
            run.events.count(
                "transformed_stack_interception_enter"
            ),
            2,
        )
        self.assertEqual(
            run.events.count(
                "transformed_stack_return_to_outer_handler"
            ),
            2,
        )


if __name__ == "__main__":
    unittest.main()
