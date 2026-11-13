"""Unrun controls; generated numbers are fixtures, never measurements."""
import unittest
from summarize_samples import summarize


def rows():
    return [{"scenario": "fixture", "variant": variant, "pair_id": str(pair),
             "process_id": f"{pair}-{variant}", "elapsed_ns": str(100 * ratio), "operations": "10"}
            for pair in range(3) for variant, ratio in [("baseline", 1), ("candidate", 2)]]


class SummaryTests(unittest.TestCase):
    def test_constant_paired_ratio(self):
        result = summarize(rows(), resamples=100)["scenarios"]["fixture"]
        self.assertAlmostEqual(result["candidate_over_baseline_geometric_mean"], 2)
        for bound in result["paired_bootstrap_percentile_95_ci"]:
            self.assertAlmostEqual(bound, 2)

    def test_incomplete_pair_rejected(self):
        with self.assertRaises(ValueError):
            summarize(rows()[:-1], resamples=100)

    def test_duplicate_process_rejected(self):
        data = rows()
        data[1]["process_id"] = data[0]["process_id"]
        with self.assertRaises(ValueError):
            summarize(data, resamples=100)

    def test_nonfinite_time_rejected(self):
        data = rows()
        data[0]["elapsed_ns"] = "nan"
        with self.assertRaises(ValueError):
            summarize(data, resamples=100)


if __name__ == "__main__":
    unittest.main()
