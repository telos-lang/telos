"""Authored controls for escaped live-world Proceed composition.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .core import (
    Arm,
    CallCert,
    DispatchKey,
    DispatchWorld,
    MachineState,
    RouteEntry,
    RouteKey,
    TypeGraph,
    publish,
)
from .interception import construct_invocation
from .interception_live_proceed import (
    invoke_live_proceed,
    retain_live_proceed,
)


class LiveProceedWorldCompositionTests(unittest.TestCase):
    def setUp(self):
        self.graph = TypeGraph(
            types=(
                "Builder",
                "Node",
                "Expr",
                "SpecialExpr",
                "Result",
                "ExprId",
                "SpecialExprId",
            ),
            parents=(
                ("Expr", ("Node",)),
                ("SpecialExpr", ("Expr",)),
                ("ExprId", ("Result",)),
                ("SpecialExprId", ("ExprId",)),
            ),
            runtime_types=(
                "Builder",
                "Expr",
                "SpecialExpr",
                "Result",
                "ExprId",
                "SpecialExprId",
            ),
        )
        self.node_arm = Arm(
            "add-node",
            ("Node",),
            "Result",
            "add-node-binding",
            "add-node-body",
        )
        self.expr_arm = Arm(
            "add-expr",
            ("Expr",),
            "ExprId",
            "add-expr-binding-v0",
            "add-expr-body-v0",
        )
        self.special_arm = Arm(
            "add-special",
            ("SpecialExpr",),
            "SpecialExprId",
            "add-special-binding-v1",
            "add-special-body-v1",
        )
        self.world0 = self.world(
            "W0",
            (self.node_arm, self.expr_arm),
        )
        self.site_cert = CallCert(
            receiver_bound="Builder",
            selector="add",
            argument_bounds=("Node",),
            result_bound="Result",
            generic_descriptor="G:Expr",
            cert_id="site-add",
        )
        self.exact_call = DispatchKey(
            "Builder",
            "add",
            ("SpecialExpr",),
            "G:Expr",
        )
        built = construct_invocation(
            self.world0,
            self.site_cert,
            self.exact_call,
        )
        self.assertTrue(built.ok, built.reasons)
        self.assertIsNotNone(built.evidence)
        self.invocation = built.evidence

    def world(self, world_id, arms):
        return DispatchWorld(
            graph=self.graph,
            entries=(
                RouteEntry(
                    RouteKey("Builder", "add"),
                    tuple(arms),
                ),
            ),
            generic_descriptors=(None, "G:Expr"),
            world_id=world_id,
        )

    def retained(self):
        retained = retain_live_proceed(
            MachineState(0, self.world0),
            capability_id="escaped-p1",
            surface="Builder",
            invocation=self.invocation,
        )
        self.assertTrue(retained.accepted, retained.reasons)
        self.assertIsNotNone(retained.capability)
        return retained

    def test_compatible_publication_can_add_new_target_specialization(self):
        retained = self.retained()
        world1 = self.world(
            "W1",
            (self.node_arm, self.expr_arm, self.special_arm),
        )

        published = publish(retained.state, world1)
        self.assertTrue(published.accepted, published.reasons)

        resumed = invoke_live_proceed(
            published.state,
            retained.capability,
            target_receiver="Builder",
        )
        self.assertTrue(resumed.ok, resumed.reasons)
        self.assertIsNotNone(resumed.selected)
        self.assertEqual(
            resumed.selected.target_arm.arm_id,
            "add-special",
        )
        self.assertEqual(
            resumed.selected.target_arm.result,
            "SpecialExprId",
        )
        self.assertEqual(
            resumed.selected.target_arm.generic,
            "G:Expr",
        )
        self.assertGreater(
            resumed.world_epoch,
            retained.capability.captured_epoch,
        )

    def test_publication_rejects_world_that_breaks_retained_arm_contract(self):
        retained = self.retained()
        # Removing the Expr arm is globally well-formed, but the broad Node
        # result is too wide for the escaped Proceed's retained ExprId bound.
        bad_world = self.world(
            "Wbad",
            (self.node_arm,),
        )

        published = publish(retained.state, bad_world)

        self.assertFalse(published.accepted)
        self.assertIn("RESULT_WIDENING", published.reasons)
        self.assertIs(published.state, retained.state)

    def test_escaped_capability_requires_live_dependency_registration(self):
        retained = self.retained()
        unregistered_state = MachineState(
            retained.state.epoch,
            retained.state.current,
            (),
        )

        resumed = invoke_live_proceed(
            unregistered_state,
            retained.capability,
            target_receiver="Builder",
        )

        self.assertFalse(resumed.ok)
        self.assertEqual(
            resumed.reasons,
            ("LIVE_PROCEED_DEPENDENCY_NOT_RETAINED",),
        )

    def test_compatible_replacement_can_change_body_without_changing_contract(self):
        retained = self.retained()
        replaced_expr = Arm(
            "add-expr",
            ("Expr",),
            "ExprId",
            "add-expr-binding-v1",
            "add-expr-body-v1",
        )
        world1 = self.world(
            "W1-body",
            (self.node_arm, replaced_expr),
        )

        published = publish(retained.state, world1)
        self.assertTrue(published.accepted, published.reasons)

        resumed = invoke_live_proceed(
            published.state,
            retained.capability,
            target_receiver="Builder",
            arguments=("Expr",),
        )
        self.assertTrue(resumed.ok, resumed.reasons)
        self.assertEqual(
            resumed.selected.target_arm.arm_id,
            "add-expr",
        )
        self.assertEqual(
            resumed.selected.target_arm.result,
            "ExprId",
        )


if __name__ == "__main__":
    unittest.main()
