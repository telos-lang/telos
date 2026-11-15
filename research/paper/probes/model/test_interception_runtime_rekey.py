"""Authored controls for production-shaped result-only runtime Rekey.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .core import TypeGraph
from .interception_production_bridge import RuntimeCallKeySnapshot
from .interception_runtime_rekey import (
    ResultMapApplication,
    ResultMapDerivation,
    StructuralSurfaceArm,
    construct_result_only_runtime_rekey,
    rekey_matches_handler_expected_result,
)


class RuntimeRekeyConstructionTests(unittest.TestCase):
    def setUp(self):
        self.graph = TypeGraph(
            types=(
                "SourceSurface",
                "TargetSurface",
                "Expr",
                "Node",
                "Result",
                "ExprId",
                "BoxResult",
                "BoxExprId",
                "GExpr",
            ),
            parents=(
                ("Expr", ("Node",)),
                ("ExprId", ("Result",)),
                ("BoxExprId", ("BoxResult",)),
            ),
            runtime_types=(
                "SourceSurface",
                "TargetSurface",
                "Expr",
                "Node",
                "ExprId",
                "BoxExprId",
                "GExpr",
            ),
        )
        self.source = RuntimeCallKeySnapshot(
            surface="SourceSurface",
            selector="add(_)",
            generics=("GExpr",),
            pack_kind="caller",
            pack="Expr",
            result="ExprId",
            intercepted=True,
        )
        self.derivation = ResultMapDerivation(
            source_surface="SourceSurface",
            target_surface="TargetSurface",
            transform_id="Box",
        )
        self.application = ResultMapApplication(
            transform_id="Box",
            source_result="ExprId",
            target_result="BoxExprId",
        )
        self.target_arms = (
            StructuralSurfaceArm(
                selector="add(_)",
                arguments=("Node",),
                result="BoxResult",
            ),
            StructuralSurfaceArm(
                selector="add(_)",
                arguments=("Expr",),
                result="BoxExprId",
            ),
        )

    def construct(self, **overrides):
        values = {
            "graph": self.graph,
            "source_arm_key": self.source,
            "source_arguments": ("Expr",),
            "derivation": self.derivation,
            "application": self.application,
            "target_arms": self.target_arms,
        }
        values.update(overrides)
        return construct_result_only_runtime_rekey(**values)

    def test_result_only_rekey_constructs_ground_target_call_key(self):
        built = self.construct()
        self.assertTrue(built.ok, built.reasons)
        self.assertIsNotNone(built.target_key)
        self.assertEqual(built.target_key.surface, "TargetSurface")
        self.assertEqual(built.target_key.selector, "add(_)")
        self.assertEqual(built.target_key.generics, ("GExpr",))
        self.assertEqual(built.target_key.pack, "Expr")
        self.assertEqual(built.target_key.result, "BoxExprId")
        self.assertFalse(built.target_key.intercepted)
        self.assertTrue(
            rekey_matches_handler_expected_result(
                built,
                "BoxExprId",
            )
        )

    def test_target_row_order_is_not_correspondence_authority(self):
        built = self.construct(
            target_arms=tuple(reversed(self.target_arms)),
        )
        self.assertTrue(built.ok, built.reasons)
        self.assertEqual(built.target_key.result, "BoxExprId")

    def test_wrong_mapped_result_is_rejected_even_with_same_arguments(self):
        target = (
            StructuralSurfaceArm(
                selector="add(_)",
                arguments=("Expr",),
                result="BoxResult",
            ),
        )
        built = self.construct(target_arms=target)
        self.assertFalse(built.ok)
        self.assertIn(
            "REKEY_TARGET_RESULT_NOT_MAPPED_RESULT",
            built.reasons,
        )

    def test_missing_corresponding_target_arm_is_rejected(self):
        target = (
            StructuralSurfaceArm(
                selector="add(_)",
                arguments=("Node",),
                result="BoxResult",
            ),
        )
        built = self.construct(target_arms=target)
        self.assertIn(
            "REKEY_TARGET_CORRESPONDING_ARM_MISSING",
            built.reasons,
        )

    def test_ambiguous_same_domain_target_arms_are_rejected(self):
        target = (
            StructuralSurfaceArm(
                selector="add(_)",
                arguments=("Expr",),
                result="BoxExprId",
            ),
            StructuralSurfaceArm(
                selector="add(_)",
                arguments=("Expr",),
                result="BoxExprId",
            ),
        )
        built = self.construct(target_arms=target)
        self.assertIn(
            "REKEY_TARGET_CORRESPONDING_ARM_AMBIGUOUS",
            built.reasons,
        )

    def test_final_target_arm_does_not_grant_transform_authority(self):
        target = (
            StructuralSurfaceArm(
                selector="add(_)",
                arguments=("Expr",),
                result="ExprId",
                is_final=True,
            ),
        )
        built = self.construct(target_arms=target)
        self.assertIn(
            "REKEY_TARGET_CORRESPONDING_ARM_MISSING",
            built.reasons,
        )

    def test_transform_provenance_must_match_application(self):
        application = ResultMapApplication(
            transform_id="Other",
            source_result="ExprId",
            target_result="BoxExprId",
        )
        built = self.construct(application=application)
        self.assertIn(
            "REKEY_TRANSFORM_ID_MISMATCH",
            built.reasons,
        )

    def test_source_key_must_be_intercepted(self):
        source = RuntimeCallKeySnapshot(
            **{
                **self.source.__dict__,
                "intercepted": False,
            }
        )
        built = self.construct(source_arm_key=source)
        self.assertIn("REKEY_SOURCE_NOT_INTERCEPTED", built.reasons)


if __name__ == "__main__":
    unittest.main()
