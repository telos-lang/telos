"""Focused controls for portable typed-interception proxy recipes."""

import copy
import unittest

from .interception_artifact_recipe import (
    HandlerRequirementRecipe,
    MappedProvenanceRecipe,
    ProxySemanticRecipe,
    RestRouteRecipe,
    TransformRecipe,
    canonical_recipe_json,
    decode_proxy_recipe,
    encode_proxy_recipe,
    unsafe_attach_process_local_overlay,
)


def fixture() -> ProxySemanticRecipe:
    return ProxySemanticRecipe(
        surface_type="Protocol::Builder",
        target_type="Class::BuilderImpl",
        handler_requirement=HandlerRequirementRecipe(
            "universe::interception",
            "Intercept<Protocol::Builder>",
        ),
        transform=TransformRecipe(
            argument_map=(
                ("Node", "LazyNode"),
                ("Expr", "LazyExpr"),
            ),
            result_map=(
                ("Result", "WrappedResult"),
                ("ExprId", "WrappedExprId"),
            ),
        ),
        mapped_provenance=(
            MappedProvenanceRecipe(
                "Protocol::Builder",
                "consume",
                "G:T=Expr",
                "consume-expr@exposed",
                "consume-expr",
            ),
            MappedProvenanceRecipe(
                "Protocol::Builder",
                "consume",
                "G:T=Node",
                "consume-node@exposed",
                "consume-node",
            ),
        ),
        rest_routes=(
            RestRouteRecipe(
                "Protocol::Builder",
                "get*",
                "getFoo",
                "G:value",
            ),
            RestRouteRecipe(
                "Protocol::Builder",
                "get*",
                "getBar",
                "G:value",
            ),
        ),
    )


class PortableProxyRecipeTests(unittest.TestCase):
    def test_semantic_recipe_roundtrips_exactly(self):
        recipe = fixture()
        self.assertEqual(
            decode_proxy_recipe(encode_proxy_recipe(recipe)),
            recipe,
        )

    def test_canonical_serialization_is_stable(self):
        recipe = fixture()
        self.assertEqual(
            canonical_recipe_json(recipe),
            canonical_recipe_json(
                decode_proxy_recipe(encode_proxy_recipe(recipe))
            ),
        )

    def test_mapped_provenance_identity_survives_roundtrip(self):
        decoded = decode_proxy_recipe(encode_proxy_recipe(fixture()))
        self.assertEqual(
            tuple(
                (row.exposed_arm_id, row.source_arm_id)
                for row in decoded.mapped_provenance
            ),
            (
                ("consume-expr@exposed", "consume-expr"),
                ("consume-node@exposed", "consume-node"),
            ),
        )

    def test_rest_exact_selector_and_fixed_generic_survive_roundtrip(self):
        decoded = decode_proxy_recipe(encode_proxy_recipe(fixture()))
        self.assertEqual(
            tuple(
                (row.exact_selector, row.generic)
                for row in decoded.rest_routes
            ),
            (
                ("getFoo", "G:value"),
                ("getBar", "G:value"),
            ),
        )

    def test_process_local_overlay_identity_is_rejected(self):
        document = unsafe_attach_process_local_overlay(
            fixture(),
            overlay_id=17,
        )
        with self.assertRaisesRegex(
            ValueError,
            "process-local identity is not portable",
        ):
            decode_proxy_recipe(document)

    def test_nested_process_local_continuation_identity_is_rejected(self):
        document = encode_proxy_recipe(fixture())
        document["handler_requirement"]["continuation_token"] = {
            "generation": 4
        }
        with self.assertRaisesRegex(
            ValueError,
            "process-local identity is not portable",
        ):
            decode_proxy_recipe(document)

    def test_duplicate_transform_source_is_rejected(self):
        document = encode_proxy_recipe(fixture())
        document["transform"]["result_map"].append(
            ["Result", "OtherWrappedResult"]
        )
        with self.assertRaisesRegex(ValueError, "duplicate source"):
            decode_proxy_recipe(document)

    def test_recipe_does_not_gain_semantics_from_local_identity(self):
        first = fixture()
        second = copy.deepcopy(first)
        self.assertEqual(canonical_recipe_json(first), canonical_recipe_json(second))
        self.assertNotIn("overlay_id", canonical_recipe_json(first))
        self.assertNotIn("dispatch_world_id", canonical_recipe_json(first))


if __name__ == "__main__":
    unittest.main()
