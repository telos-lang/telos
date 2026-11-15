"""Authored controls for production-shaped result-only runtime Rekey.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .core import TypeGraph
from .interception_production_bridge import RuntimeCallKeySnapshot
from .interception_runtime_rekey import (
    PreloweredMappedResultRecipe,
    ResultMapDerivation,
    StructuralSurfaceArm,
    audit_rekey_against_normalized_surface,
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
            derivation_id="map-box",
        )
        self.recipe = PreloweredMappedResultRecipe(
            derivation_id="map-box",
            arm_parameter="Arm",
            source_result="ExprId",
            mapped_result="BoxExprId",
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
            "derivation": self.derivation,
            "recipe": self.recipe,
        }
        values.update(overrides)
        return construct_result_only_runtime_rekey(**values)

    def audit_surface(self, construction, **overrides):
        values = {
            "construction": construction,
            "source_arguments": ("Expr",),
            "target_arms": self.target_arms,
        }
        values.update(overrides)
        return audit_rekey_against_normalized_surface(**values)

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

    def test_runtime_construction_does_not_require_target_surface_scan(self):
        built = self.construct()
        self.assertTrue(built.ok, built.reasons)
        self.assertEqual(built.target_key.result, "BoxExprId")

    def test_normalized_surface_is_an_independent_oracle_check(self):
        built = self.construct()
        audit = self.audit_surface(built)
        self.assertTrue(audit.ok, audit.reasons)

    def test_target_row_order_is_not_correspondence_authority(self):
        built = self.construct()
        audit = self.audit_surface(
            built,
            target_arms=tuple(reversed(self.target_arms)),
        )
        self.assertTrue(audit.ok, audit.reasons)

    def test_wrong_target_surface_result_is_detected_by_oracle_not_minting(self):
        built = self.construct()
        target = (
            StructuralSurfaceArm(
                selector="add(_)",
                arguments=("Expr",),
                result="BoxResult",
            ),
        )
        audit = self.audit_surface(built, target_arms=target)
        self.assertFalse(audit.ok)
        self.assertIn(
            "REKEY_TARGET_RESULT_NOT_RECIPE_RESULT",
            audit.reasons,
        )
        self.assertTrue(built.ok)

    def test_missing_corresponding_target_arm_is_oracle_failure(self):
        built = self.construct()
        target = (
            StructuralSurfaceArm(
                selector="add(_)",
                arguments=("Node",),
                result="BoxResult",
            ),
        )
        audit = self.audit_surface(built, target_arms=target)
        self.assertIn(
            "REKEY_TARGET_CORRESPONDING_ARM_MISSING",
            audit.reasons,
        )

    def test_ambiguous_same_domain_target_arms_are_oracle_failure(self):
        built = self.construct()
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
        audit = self.audit_surface(built, target_arms=target)
        self.assertIn(
            "REKEY_TARGET_CORRESPONDING_ARM_AMBIGUOUS",
            audit.reasons,
        )

    def test_final_target_arm_is_not_a_mapped_surface_match(self):
        built = self.construct()
        target = (
            StructuralSurfaceArm(
                selector="add(_)",
                arguments=("Expr",),
                result="ExprId",
                is_final=True,
            ),
        )
        audit = self.audit_surface(built, target_arms=target)
        self.assertIn(
            "REKEY_TARGET_CORRESPONDING_ARM_MISSING",
            audit.reasons,
        )

    def test_recipe_must_share_compiler_derivation_identity(self):
        recipe = PreloweredMappedResultRecipe(
            derivation_id="other-map",
            arm_parameter="Arm",
            source_result="ExprId",
            mapped_result="BoxExprId",
        )
        built = self.construct(recipe=recipe)
        self.assertIn(
            "REKEY_RECIPE_DERIVATION_MISMATCH",
            built.reasons,
        )

    def test_recipe_must_bind_actual_source_arm_result_not_site_result(self):
        recipe = PreloweredMappedResultRecipe(
            derivation_id="map-box",
            arm_parameter="Arm",
            source_result="Result",
            mapped_result="BoxResult",
        )
        built = self.construct(recipe=recipe)
        self.assertIn(
            "REKEY_RECIPE_BOUND_TO_NON_ARM_RESULT",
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

    def test_non_result_map_derivation_is_outside_first_rekey_scope(self):
        derivation = ResultMapDerivation(
            source_surface="SourceSurface",
            target_surface="TargetSurface",
            derivation_id="map-args",
            kind="MapArguments",
        )
        recipe = PreloweredMappedResultRecipe(
            derivation_id="map-args",
            arm_parameter="Arm",
            source_result="ExprId",
            mapped_result="BoxExprId",
        )
        built = self.construct(derivation=derivation, recipe=recipe)
        self.assertIn(
            "REKEY_DERIVATION_NOT_RESULT_MAP",
            built.reasons,
        )


if __name__ == "__main__":
    unittest.main()
