"""Authored controls for production interception structure correspondence.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .core import TypeGraph
from .interception_production_bridge import (
    HandlerDeliverySnapshot,
    InterceptionCallSnapshot,
    RuntimeCallKeySnapshot,
    analyze_production_correspondence,
)


class ProductionInterceptionBridgeTests(unittest.TestCase):
    def setUp(self):
        self.graph = TypeGraph(
            types=(
                "Surface",
                "GExpr",
                "Result",
                "ExprId",
                "BoxExprId",
            ),
            parents=(
                ("ExprId", ("Result",)),
            ),
            runtime_types=(
                "Surface",
                "GExpr",
                "ExprId",
                "BoxExprId",
            ),
        )

    def call(self):
        site = RuntimeCallKeySnapshot(
            surface="Surface",
            selector="add(_)",
            generics=("GExpr",),
            pack_kind="caller",
            pack="CallerPack",
            result="Result",
            intercepted=False,
        )
        arm = RuntimeCallKeySnapshot(
            surface="Surface",
            selector="add(_)",
            generics=("GExpr",),
            pack_kind="caller",
            pack=("ExprId",),
            result="ExprId",
            intercepted=True,
        )
        return InterceptionCallSnapshot(
            surface="Surface",
            selector="add(_)",
            type_arguments=("GExpr",),
            selected_arm_id="add-expr",
            selected_arm_result="ExprId",
            result_type="ExprId",
            caller_message_result="Result",
            site_key=site,
            arm_key=arm,
        )

    def test_current_ordinary_runtime_shape_decodes(self):
        analysis = analyze_production_correspondence(
            self.graph,
            self.call(),
            HandlerDeliverySnapshot(
                mode="ordinary",
                expected_result="ExprId",
            ),
        )
        self.assertTrue(analysis.ordinary_ok, analysis.reasons)
        self.assertTrue(analysis.mapped_ok, analysis.reasons)
        self.assertIn(
            "PROD_ARM_PACK_USES_CALLER_VARIANT_FOR_SELECTED_ARM",
            analysis.observations,
        )


    def test_documented_lanes_variant_is_not_current_ground_arm_representation(self):
        call = self.call()
        lanes_arm = RuntimeCallKeySnapshot(
            surface=call.arm_key.surface,
            selector=call.arm_key.selector,
            generics=call.arm_key.generics,
            pack_kind="lanes",
            pack=("ExprId",),
            result=call.arm_key.result,
            intercepted=True,
        )
        call = InterceptionCallSnapshot(
            **{
                **call.__dict__,
                "arm_key": lanes_arm,
            }
        )
        analysis = analyze_production_correspondence(
            self.graph,
            call,
            HandlerDeliverySnapshot("ordinary", "ExprId"),
        )
        self.assertIn(
            "PROD_ARM_PACK_NOT_CURRENT_GROUND_REPRESENTATION",
            analysis.reasons,
        )

    def test_site_result_must_come_from_closed_caller_message(self):
        call = self.call()
        bad_site = RuntimeCallKeySnapshot(
            surface=call.site_key.surface,
            selector=call.site_key.selector,
            generics=call.site_key.generics,
            pack_kind=call.site_key.pack_kind,
            pack=call.site_key.pack,
            result="ExprId",
            intercepted=False,
        )
        call = InterceptionCallSnapshot(
            **{
                **call.__dict__,
                "site_key": bad_site,
            }
        )
        analysis = analyze_production_correspondence(
            self.graph,
            call,
            HandlerDeliverySnapshot("ordinary", "ExprId"),
        )
        self.assertIn(
            "PROD_SITE_RESULT_NOT_CALLER_MESSAGE_RESULT",
            analysis.reasons,
        )

    def test_selected_arm_result_must_equal_arm_key_result(self):
        call = self.call()
        bad_arm = RuntimeCallKeySnapshot(
            surface=call.arm_key.surface,
            selector=call.arm_key.selector,
            generics=call.arm_key.generics,
            pack_kind=call.arm_key.pack_kind,
            pack=call.arm_key.pack,
            result="Result",
            intercepted=True,
        )
        call = InterceptionCallSnapshot(
            **{
                **call.__dict__,
                "arm_key": bad_arm,
            }
        )
        analysis = analyze_production_correspondence(
            self.graph,
            call,
            HandlerDeliverySnapshot("ordinary", "ExprId"),
        )
        self.assertIn("PROD_ARM_KEY_RESULT_DRIFT", analysis.reasons)

    def test_site_and_arm_must_share_fixed_generics(self):
        call = self.call()
        bad_arm = RuntimeCallKeySnapshot(
            surface=call.arm_key.surface,
            selector=call.arm_key.selector,
            generics=(),
            pack_kind=call.arm_key.pack_kind,
            pack=call.arm_key.pack,
            result=call.arm_key.result,
            intercepted=True,
        )
        call = InterceptionCallSnapshot(
            **{
                **call.__dict__,
                "arm_key": bad_arm,
            }
        )
        analysis = analyze_production_correspondence(
            self.graph,
            call,
            HandlerDeliverySnapshot("ordinary", "ExprId"),
        )
        self.assertIn("PROD_ARM_GENERICS_MISMATCH", analysis.reasons)

    def test_mapped_delivery_is_not_promoted_without_runtime_rekey_witness(self):
        analysis = analyze_production_correspondence(
            self.graph,
            self.call(),
            HandlerDeliverySnapshot(
                mode="mapped",
                expected_result="BoxExprId",
                resolved_result_type="BoxExprId",
            ),
        )
        self.assertTrue(analysis.source_arm_correspondence_ok)
        self.assertFalse(analysis.mapped_ok)
        self.assertIn(
            "PROD_REKEY_RUNTIME_REDUCTION_UNEVIDENCED",
            analysis.reasons,
        )

    def test_mapped_unresolved_handler_result_fallback_is_not_rekey_evidence(self):
        analysis = analyze_production_correspondence(
            self.graph,
            self.call(),
            HandlerDeliverySnapshot(
                mode="mapped",
                expected_result="BoxExprId",
                rekey_result_witness="BoxExprId",
                resolved_result_type=None,
            ),
        )
        self.assertFalse(analysis.mapped_ok)
        self.assertIn(
            "PROD_MAPPED_HANDLER_RESULT_WOULD_FALL_BACK_TO_SOURCE_ARM",
            analysis.reasons,
        )

    def test_explicit_runtime_rekey_witness_closes_mapped_delivery_boundary(self):
        analysis = analyze_production_correspondence(
            self.graph,
            self.call(),
            HandlerDeliverySnapshot(
                mode="mapped",
                expected_result="BoxExprId",
                rekey_result_witness="BoxExprId",
                resolved_result_type="BoxExprId",
            ),
        )
        self.assertTrue(analysis.source_arm_correspondence_ok)
        self.assertTrue(analysis.mapped_ok, analysis.reasons)


if __name__ == "__main__":
    unittest.main()
