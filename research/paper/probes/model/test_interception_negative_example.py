"""Authored TI-N1 integration controls; intentionally not executed."""

import unittest

from .core import DispatchKey
from .interception import construct_invocation, rekey_in_mapped_route
from .interception_examples import canonical_site_only_counterexample


class CanonicalNegativeExampleTests(unittest.TestCase):
    def test_route_and_armwise_mapping_are_admitted_before_negative_witness(self):
        example = canonical_site_only_counterexample()
        self.assertTrue(example.route_admitted)
        self.assertTrue(example.transform.monotone_on(
            (
                example.branch_regions[0],
                example.branch_regions[1],
                example.site_only.site_input,
            )
        ))

    def test_site_only_has_mixed_witness_but_arm_indexed_rule_does_not(self):
        example = canonical_site_only_counterexample()
        self.assertFalse(example.site_only.safe)
        self.assertEqual(
            example.site_only.witness_atoms,
            frozenset(("box-mixed",)),
        )
        self.assertTrue(example.arm_indexed_safe)

    def test_each_runtime_branch_rekeys_to_its_corresponding_mapped_arm(self):
        example = canonical_site_only_counterexample()
        assert example.mapped_route.route is not None

        expected = {
            "Expr": ("add-expr", "BoxExprId"),
            "Stmt": ("add-stmt", "BoxStmtId"),
        }
        for runtime_type, expected_pair in expected.items():
            exact = DispatchKey(
                "Builder",
                "add",
                (runtime_type,),
            )
            built = construct_invocation(
                example.world,
                example.cert,
                exact,
            )
            self.assertTrue(built.ok)
            assert built.evidence is not None

            rekeyed = rekey_in_mapped_route(
                built.evidence,
                example.mapped_route.route,
            )
            self.assertTrue(rekeyed.ok)
            assert rekeyed.target is not None
            self.assertEqual(
                (
                    rekeyed.target.source_arm_id,
                    rekeyed.target.result,
                ),
                expected_pair,
            )

    def test_broad_site_result_is_not_used_as_selected_arm_result(self):
        example = canonical_site_only_counterexample()
        exact = DispatchKey(
            "Builder",
            "add",
            ("Expr",),
        )
        built = construct_invocation(
            example.world,
            example.cert,
            exact,
        )
        assert built.evidence is not None

        self.assertEqual(
            built.evidence.site.result,
            "Result",
        )
        self.assertEqual(
            built.evidence.arm.result,
            "ExprId",
        )
        self.assertNotEqual(
            example.mapping.apply(
                built.evidence.site.result
            ),
            example.mapping.apply(
                built.evidence.arm.result
            ),
        )


if __name__ == "__main__":
    unittest.main()
