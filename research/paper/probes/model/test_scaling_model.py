"""Authored structural scaling controls. Intentionally not executed here."""

import unittest

from .scaling import measure_case, run_matrix


class ScalingModelTests(unittest.TestCase):
    def test_domain_cell_count_matches_receiver_times_argument_power(self):
        row = measure_case(
            seed=0,
            receiver_depth=3,
            argument_depth=4,
            result_depth=4,
            arity=2,
            arm_count=2,
        )
        self.assertEqual(row["status"], "measured")
        self.assertEqual(row["call_domain_cells"], 3 * (4 ** 2))

    def test_sparse_unrelated_change_rechecks_no_indexed_dependency(self):
        row = measure_case(
            seed=1,
            receiver_depth=4,
            argument_depth=3,
            result_depth=3,
            arity=1,
            arm_count=2,
        )
        sparse = row["variants"]["unrelated-change"]
        self.assertEqual(sparse["changed_route_keys"], 1)
        self.assertEqual(sparse["affected_dependency_indexes"], 0)
        self.assertTrue(sparse["verdicts_equal"])
        self.assertGreater(sparse["projection_exact_calls"], 0)

    def test_dense_change_and_full_checker_agree(self):
        row = measure_case(
            seed=2,
            receiver_depth=4,
            argument_depth=4,
            result_depth=4,
            arity=1,
            arm_count=3,
        )
        dense = row["variants"]["dense-order-change"]
        self.assertTrue(dense["verdicts_equal"])
        self.assertGreaterEqual(
            dense["incremental"]["checker_budget_units"],
            1,
        )

    def test_zero_budget_is_reported_as_controlled_nonacceptance(self):
        row = measure_case(
            seed=3,
            receiver_depth=2,
            argument_depth=2,
            result_depth=2,
            arity=1,
            arm_count=1,
            refusal_budget=0,
        )
        refusal = row["variants"]["zero-change"]["controlled_refusal"]
        self.assertIsNotNone(refusal)
        self.assertEqual(refusal["limit"], 0)
        self.assertEqual(refusal["decision"]["kind"], "unknown")
        self.assertIn(
            "RESOURCE_EXHAUSTED",
            refusal["decision"]["reasons"],
        )

    def test_small_matrix_requires_full_incremental_agreement(self):
        result = run_matrix(
            start_seed=0,
            receiver_depths=(1, 2),
            argument_depths=(1, 2),
            arities=(0, 1),
            arm_counts=(1, 2),
            refusal_budget=0,
        )
        self.assertEqual(result["mismatches"], [])
        self.assertEqual(result["baseline_failures"], [])


if __name__ == "__main__":
    unittest.main()
