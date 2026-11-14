"""Authored controls for the structural differential sweep. Not run here."""

import unittest

from .structural_sweep import run_sweep


class StructuralSweepTests(unittest.TestCase):
    def test_small_generated_sweep_has_no_full_incremental_mismatch(self):
        result = run_sweep(start_seed=0, cases=8, arity=1)
        self.assertEqual(result["baseline_failures"], [])
        self.assertEqual(result["mismatches"], [])
        self.assertEqual(result["comparisons"], 8 * 6)

    def test_zero_arity_generated_sweep_is_supported(self):
        result = run_sweep(start_seed=0, cases=4, arity=0)
        self.assertEqual(result["baseline_failures"], [])
        self.assertEqual(result["mismatches"], [])
        self.assertEqual(result["comparisons"], 4 * 6)


if __name__ == "__main__":
    unittest.main()
