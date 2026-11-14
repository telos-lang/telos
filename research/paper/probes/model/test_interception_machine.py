"""Authored controls for the fixed-surface interception machine.

Intentionally not executed in the no-run research workstream.
"""

import unittest

from .core import CallCert, DispatchKey, DispatchWorld, RouteEntry
from .interception import FinalityIndex, ResultRekey
from .interception_examples import canonical_site_only_counterexample
from .interception_machine import (
    DoneState,
    HandlerProgram,
    HandlerState,
    MachineSpec,
    Proceed,
    RejectedState,
    ReturnLast,
    ReturnType,
    StackContinuation,
    StackHandoffState,
    StackMachineState,
    StubState,
    TargetState,
    build_machine_context,
    build_stack_handoff,
    run_stack_to_terminal,
    stack_state_invariant,
    stack_step,
    start_stack,
    state_invariant,
    step,
)


def exact_expr_call():
    return DispatchKey(
        "Builder",
        "add",
        ("Expr",),
    )


def expr_arm_site_cert():
    return CallCert(
        receiver_bound="Builder",
        selector="add",
        argument_bounds=("Expr",),
        result_bound="ExprId",
    )


class FixedSurfaceInterceptionMachineTests(unittest.TestCase):
    def test_identity_handler_proceed_then_return_last_preserves_site(self):
        example = canonical_site_only_counterexample()
        spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )

        state = StubState(spec)
        self.assertTrue(state_invariant(state))

        entered = step(state)
        self.assertEqual(entered.event, "interception_enter")
        self.assertIsInstance(entered.state, HandlerState)
        self.assertTrue(state_invariant(entered.state))

        proceeded = step(entered.state)
        self.assertEqual(proceeded.event, "proceed_select")
        self.assertIsInstance(proceeded.state, TargetState)
        self.assertEqual(
            proceeded.state.target_arm.result,
            "ExprId",
        )
        self.assertTrue(state_invariant(proceeded.state))

        resumed = step(proceeded.state)
        self.assertEqual(
            resumed.event,
            "target_return_to_handler",
        )
        self.assertIsInstance(resumed.state, HandlerState)
        self.assertEqual(
            resumed.state.last_target_result,
            "ExprId",
        )
        self.assertTrue(state_invariant(resumed.state))

        returned = step(resumed.state)
        self.assertEqual(
            returned.event,
            "handler_return_last",
        )
        self.assertIsInstance(returned.state, DoneState)
        self.assertEqual(returned.state.result_type, "ExprId")
        self.assertTrue(state_invariant(returned.state))

    def test_proceed_can_reselect_narrower_target_than_source_arm(self):
        example = canonical_site_only_counterexample()
        broad = example.source_entry.arms[0]
        source_world = DispatchWorld(
            graph=example.graph,
            entries=(
                RouteEntry(
                    example.source_entry.key,
                    (broad,),
                ),
            ),
        )
        spec = MachineSpec(
            source_world=source_world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )

        built = build_machine_context(spec)
        self.assertTrue(built.ok)
        assert built.context is not None
        self.assertEqual(
            built.context.invocation.arm.arm_id,
            "add-node",
        )
        self.assertEqual(
            built.context.invocation.arm.result,
            "Result",
        )

        entered = step(StubState(spec))
        proceeded = step(entered.state)
        self.assertIsInstance(proceeded.state, TargetState)
        self.assertEqual(
            proceeded.state.target_arm.result,
            "ExprId",
        )
        self.assertEqual(
            proceeded.state.target_arm.arm_id,
            "add-expr",
        )

    def test_mapped_handler_bound_is_rekeyed_arm_not_mapped_site(self):
        example = canonical_site_only_counterexample()
        spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnType("BoxExprId"),
                )
            ),
            result_mapping=example.mapping,
        )

        built = build_machine_context(spec)
        self.assertTrue(built.ok)
        assert built.context is not None
        self.assertEqual(
            built.context.handler_result_bound,
            "BoxExprId",
        )
        self.assertIn(
            "BoxExprId",
            built.context.caller_result_bounds,
        )
        self.assertNotEqual(
            built.context.handler_result_bound,
            example.mapping.apply(
                built.context.invocation.site.result
            ),
        )

        entered = step(StubState(spec))
        proceeded = step(entered.state)
        resumed = step(proceeded.state)
        returned = step(resumed.state)

        self.assertIsInstance(returned.state, DoneState)
        self.assertEqual(
            returned.state.result_type,
            "BoxExprId",
        )
        self.assertTrue(state_invariant(returned.state))

    def test_mapped_handler_cannot_return_untransformed_proceed_value(self):
        example = canonical_site_only_counterexample()
        spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
            result_mapping=example.mapping,
        )

        entered = step(StubState(spec))
        proceeded = step(entered.state)
        resumed = step(proceeded.state)
        rejected = step(resumed.state)

        self.assertIsInstance(rejected.state, RejectedState)
        self.assertIn(
            "HANDLER_LAST_RESULT_EXCEEDS_BOUND",
            rejected.state.reasons,
        )

    def test_zero_proceed_handler_can_return_selected_arm_value(self):
        example = canonical_site_only_counterexample()
        spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (ReturnType("ExprId"),)
            ),
        )

        entered = step(StubState(spec))
        returned = step(entered.state)
        self.assertIsInstance(returned.state, DoneState)
        self.assertEqual(returned.state.result_type, "ExprId")
        self.assertTrue(state_invariant(returned.state))

    def test_final_source_arm_bypasses_handler_program(self):
        example = canonical_site_only_counterexample()
        finality = FinalityIndex(
            ((example.source_entry.key, "add-expr"),)
        )
        spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (ReturnType("ExprId"),)
            ),
            finality=finality,
        )

        bypass = step(StubState(spec))
        self.assertEqual(bypass.event, "final_bypass")
        self.assertIsInstance(bypass.state, TargetState)
        self.assertTrue(bypass.state.return_to_caller)

        returned = step(bypass.state)
        self.assertEqual(
            returned.event,
            "target_return_to_caller",
        )
        self.assertIsInstance(returned.state, DoneState)
        self.assertTrue(returned.state.bypassed)
        self.assertEqual(returned.state.result_type, "ExprId")


    def test_finality_is_decided_from_more_specific_target_arm(self):
        example = canonical_site_only_counterexample()
        broad = example.source_entry.arms[0]
        source_world = DispatchWorld(
            graph=example.graph,
            entries=(
                RouteEntry(
                    example.source_entry.key,
                    (broad,),
                ),
            ),
        )
        finality = FinalityIndex(
            ((example.source_entry.key, "add-expr"),)
        )
        spec = MachineSpec(
            source_world=source_world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
            finality=finality,
        )

        built = build_machine_context(spec)
        self.assertTrue(built.ok)
        assert built.context is not None
        self.assertEqual(
            built.context.invocation.arm.arm_id,
            "add-node",
        )
        self.assertEqual(
            built.context.entry_target_arm.arm_id,
            "add-expr",
        )
        self.assertTrue(built.context.target_final)
        self.assertTrue(built.bypass)

        bypass = step(StubState(spec))
        self.assertEqual(bypass.event, "final_bypass")
        self.assertIsInstance(bypass.state, TargetState)
        self.assertEqual(
            bypass.state.target_arm.arm_id,
            "add-expr",
        )

    def test_nonidentity_mapping_cannot_accept_direct_final_result(self):
        example = canonical_site_only_counterexample()
        finality = FinalityIndex(
            ((example.source_entry.key, "add-expr"),)
        )
        spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (ReturnType("BoxExprId"),)
            ),
            finality=finality,
            result_mapping=example.mapping,
        )

        built = build_machine_context(spec)
        self.assertTrue(built.ok)
        self.assertTrue(built.bypass)

        rejected = step(StubState(spec))
        self.assertIsInstance(rejected.state, RejectedState)
        self.assertIn(
            "MACHINE_FINAL_BYPASS_RESULT_OUTSIDE_CALLER",
            rejected.state.reasons,
        )

    def test_identity_mapping_allows_final_bypass(self):
        example = canonical_site_only_counterexample()
        finality = FinalityIndex(
            ((example.source_entry.key, "add-expr"),)
        )
        identity = ResultRekey(
            (
                ("Result", "Result"),
                ("ExprId", "ExprId"),
                ("StmtId", "StmtId"),
            )
        )
        spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (ReturnType("ExprId"),)
            ),
            finality=finality,
            result_mapping=identity,
        )

        built = build_machine_context(spec)
        self.assertTrue(built.ok)
        self.assertTrue(built.bypass)

        bypass = step(StubState(spec))
        returned = step(bypass.state)
        self.assertIsInstance(returned.state, DoneState)
        self.assertTrue(returned.state.bypassed)
        self.assertTrue(state_invariant(returned.state))

    def test_replacement_arguments_outside_arm_contract_reject(self):
        example = canonical_site_only_counterexample()
        spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(("Node",)),
                    ReturnLast(),
                )
            ),
        )

        entered = step(StubState(spec))
        rejected = step(entered.state)
        self.assertIsInstance(rejected.state, RejectedState)
        self.assertIn(
            "PROCEED_ARGUMENT_OUTSIDE_ARM",
            rejected.state.reasons,
        )

    def test_same_surface_stack_handoff_uses_outer_arm_as_inner_site(self):
        example = canonical_site_only_counterexample()
        outer_spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )
        outer = build_machine_context(outer_spec)
        self.assertTrue(outer.ok)
        assert outer.context is not None

        inner_spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=expr_arm_site_cert(),
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (ReturnType("ExprId"),)
            ),
        )

        built = build_stack_handoff(
            outer.context,
            inner_spec,
        )
        self.assertTrue(built.ok)
        assert built.context is not None
        self.assertEqual(
            built.context.invocation.site.arguments,
            outer.context.invocation.arm.arguments,
        )
        self.assertEqual(
            built.context.invocation.site.result,
            outer.context.invocation.arm.result,
        )

        handoff = StackHandoffState(
            outer.context,
            inner_spec,
        )
        self.assertTrue(state_invariant(handoff))
        entered = step(handoff)
        self.assertEqual(
            entered.event,
            "stack_interception_enter",
        )
        self.assertIsInstance(
            entered.state,
            HandlerState,
        )
        self.assertTrue(state_invariant(entered.state))

    def test_stack_handoff_rejects_reusing_original_broad_site(self):
        example = canonical_site_only_counterexample()
        outer_spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )
        outer = build_machine_context(outer_spec)
        assert outer.context is not None

        inner_spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (ReturnType("ExprId"),)
            ),
        )

        built = build_stack_handoff(
            outer.context,
            inner_spec,
        )
        self.assertFalse(built.ok)
        self.assertIn(
            "STACK_ARGUMENTS_NOT_OUTER_ARM",
            built.reasons,
        )
        self.assertIn(
            "STACK_RESULT_NOT_OUTER_ARM",
            built.reasons,
        )

    def test_stack_handoff_rejects_generic_reconstruction(self):
        example = canonical_site_only_counterexample()
        outer_spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )
        outer = build_machine_context(outer_spec)
        assert outer.context is not None

        inner_spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=CallCert(
                receiver_bound="Builder",
                selector="add",
                argument_bounds=("Expr",),
                result_bound="ExprId",
                generic_descriptor="re-inferred",
            ),
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (ReturnType("ExprId"),)
            ),
        )

        built = build_stack_handoff(
            outer.context,
            inner_spec,
        )
        self.assertFalse(built.ok)
        self.assertIn(
            "STACK_GENERIC_NOT_OUTER_ARM",
            built.reasons,
        )

    def test_transformed_stack_handoff_is_explicitly_out_of_scope(self):
        example = canonical_site_only_counterexample()
        outer_spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )
        outer = build_machine_context(outer_spec)
        assert outer.context is not None

        inner_spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=expr_arm_site_cert(),
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (ReturnType("BoxExprId"),)
            ),
            result_mapping=example.mapping,
        )

        built = build_stack_handoff(
            outer.context,
            inner_spec,
        )
        self.assertFalse(built.ok)
        self.assertIn(
            "STACK_TRANSFORMED_HANDOFF_OUT_OF_SCOPE",
            built.reasons,
        )

    def test_two_layer_stack_unwinds_inner_result_to_outer_handler(self):
        example = canonical_site_only_counterexample()
        outer = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )
        inner = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=expr_arm_site_cert(),
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )

        state = start_stack((outer, inner))
        self.assertTrue(stack_state_invariant(state))

        events = []
        for _ in range(7):
            outcome = stack_step(state)
            self.assertTrue(outcome.advanced)
            events.append(outcome.event)
            state = outcome.state
            self.assertTrue(stack_state_invariant(state))

        self.assertEqual(
            events,
            [
                "interception_enter",
                "stack_interception_enter",
                "proceed_select",
                "target_return_to_handler",
                "handler_return_last",
                "stack_return_to_outer_handler",
                "handler_return_last",
            ],
        )
        self.assertIsInstance(state.active, DoneState)
        self.assertEqual(state.depth, 0)
        self.assertEqual(state.continuations, ())
        self.assertEqual(state.active.result_type, "ExprId")

        terminal = stack_step(state)
        self.assertFalse(terminal.advanced)
        self.assertEqual(terminal.event, "terminal")

    def test_three_layer_stack_unwinds_through_every_suspended_handler(self):
        example = canonical_site_only_counterexample()
        outer = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )
        middle = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=expr_arm_site_cert(),
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )
        inner = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=expr_arm_site_cert(),
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )

        run = run_stack_to_terminal(
            (outer, middle, inner),
        )

        self.assertTrue(run.invariant_holds)
        self.assertIsInstance(
            run.terminal.active,
            DoneState,
        )
        self.assertEqual(
            run.terminal.active.result_type,
            "ExprId",
        )
        self.assertEqual(
            run.terminal.continuations,
            (),
        )
        self.assertEqual(
            run.events.count(
                "stack_interception_enter"
            ),
            2,
        )
        self.assertEqual(
            run.events.count(
                "stack_return_to_outer_handler"
            ),
            2,
        )

    def test_stack_proceed_arguments_must_match_inner_exact_call(self):
        example = canonical_site_only_counterexample()
        outer = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(arguments=("Expr",)),
                    ReturnLast(),
                )
            ),
        )
        inner = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=expr_arm_site_cert(),
            exact_call=DispatchKey(
                "Builder",
                "add",
                ("Stmt",),
            ),
            target_receiver="Builder",
            program=HandlerProgram(
                (ReturnType("ExprId"),)
            ),
        )

        state = start_stack((outer, inner))
        entered = stack_step(state)
        self.assertEqual(
            entered.event,
            "interception_enter",
        )
        rejected = stack_step(entered.state)
        self.assertEqual(
            rejected.event,
            "stack_reject",
        )
        self.assertIsInstance(
            rejected.state.active,
            RejectedState,
        )
        self.assertIn(
            "STACK_EXACT_ARGUMENTS_NOT_PROCEED_ARGUMENTS",
            rejected.state.active.reasons,
        )

    def test_stack_unwind_rejects_result_wider_than_outer_arm(self):
        example = canonical_site_only_counterexample()
        outer_spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(
                (
                    Proceed(),
                    ReturnLast(),
                )
            ),
        )
        outer = build_machine_context(outer_spec)
        self.assertTrue(outer.ok)
        assert outer.context is not None

        continuation = StackContinuation(
            depth=0,
            context=outer.context,
            remaining=(ReturnLast(),),
        )
        mutated = StackMachineState(
            specs=(outer_spec, outer_spec),
            depth=1,
            active=DoneState(
                outer.context,
                "Result",
            ),
            continuations=(continuation,),
        )

        rejected = stack_step(mutated)
        self.assertEqual(
            rejected.event,
            "stack_reject",
        )
        self.assertIsInstance(
            rejected.state.active,
            RejectedState,
        )
        self.assertIn(
            "STACK_RETURN_WIDENS_OUTER_ARM",
            rejected.state.active.reasons,
        )

    def test_empty_handler_program_is_not_a_well_typed_context(self):
        example = canonical_site_only_counterexample()
        spec = MachineSpec(
            source_world=example.world,
            target_world=example.world,
            site_cert=example.cert,
            exact_call=exact_expr_call(),
            target_receiver="Builder",
            program=HandlerProgram(()),
        )
        built = build_machine_context(spec)
        self.assertFalse(built.ok)
        self.assertIn(
            "MACHINE_CONTEXT_INVARIANT_FAILED",
            built.reasons,
        )


if __name__ == "__main__":
    unittest.main()
