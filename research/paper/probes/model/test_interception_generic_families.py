"""Focused controls for transformed symbolic generic route families."""

import unittest

from .interception_generic_families import (
    GenericArmFamily,
    TypeApp,
    TypeConst,
    TypeVar,
    commutes_for_environment,
    instantiate_arm,
    instantiate_then_map,
    map_arm_family,
    map_then_instantiate,
    unsafe_reinfer_after_mapping,
)


class GenericFamilyCoherenceTests(unittest.TestCase):
    def setUp(self):
        self.family = GenericArmFamily(
            family_id="route[T]",
            binders=("T",),
            parameters=(TypeVar("T"), TypeApp("List", TypeVar("T"))),
            result=TypeApp("Option", TypeVar("T")),
        )
        self.g_expr = (("T", TypeConst("Expr")),)
        self.g_node = (("T", TypeConst("Node")),)

    def test_mapping_and_fixed_instantiation_commute(self):
        self.assertTrue(
            commutes_for_environment(
                self.family,
                self.g_expr,
                argument_constructor="Lazy",
                result_constructor="Wrapped",
            )
        )
        self.assertEqual(
            map_then_instantiate(
                self.family,
                self.g_expr,
                argument_constructor="Lazy",
                result_constructor="Wrapped",
            ),
            instantiate_then_map(
                self.family,
                self.g_expr,
                argument_constructor="Lazy",
                result_constructor="Wrapped",
            ),
        )

    def test_source_and_exposed_ground_arms_retain_same_generic_environment(self):
        source = instantiate_arm(self.family, self.g_expr)
        exposed = map_then_instantiate(
            self.family,
            self.g_expr,
            argument_constructor="Lazy",
            result_constructor="Wrapped",
        )
        self.assertEqual(source.generic_environment, self.g_expr)
        self.assertEqual(exposed.generic_environment, self.g_expr)

    def test_different_ground_generic_environment_changes_arm_shape(self):
        expr = instantiate_arm(self.family, self.g_expr)
        node = instantiate_arm(self.family, self.g_node)
        self.assertNotEqual(expr.parameters, node.parameters)
        self.assertNotEqual(expr.result, node.result)

    def test_reinference_after_mapping_is_observable_and_forbidden(self):
        mapped = map_arm_family(
            self.family,
            argument_constructor="Lazy",
            result_constructor="Wrapped",
        )
        fixed = map_then_instantiate(
            self.family,
            self.g_expr,
            argument_constructor="Lazy",
            result_constructor="Wrapped",
        )
        mutant = unsafe_reinfer_after_mapping(
            mapped,
            self.g_expr,
            self.g_node,
        )
        self.assertNotEqual(mutant, fixed)
        self.assertEqual(mutant.generic_environment, self.g_node)
        self.assertEqual(fixed.generic_environment, self.g_expr)

    def test_missing_or_extra_generic_bindings_are_rejected(self):
        with self.assertRaisesRegex(ValueError, "generic environment mismatch"):
            instantiate_arm(self.family, ())
        with self.assertRaisesRegex(ValueError, "generic environment mismatch"):
            instantiate_arm(
                self.family,
                (
                    ("T", TypeConst("Expr")),
                    ("U", TypeConst("Node")),
                ),
            )

    def test_undeclared_binder_reference_is_rejected(self):
        bad = GenericArmFamily(
            family_id="bad[T]",
            binders=("T",),
            parameters=(TypeVar("U"),),
            result=TypeVar("T"),
        )
        with self.assertRaisesRegex(ValueError, "undeclared generic binder"):
            instantiate_arm(bad, self.g_expr)


if __name__ == "__main__":
    unittest.main()
