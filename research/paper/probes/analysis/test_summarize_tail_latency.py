"""Unrun controls for hierarchical dispatch tail analysis."""

import unittest

from summarize_tail_latency import summarize_tail_latency


def rows():
    return [
        {
            "scenario": "mono",
            "variant": "capture",
            "process_id": f"p{process_id}",
            "block_id": f"b{block_id}",
            "operation_index": str(operation_index),
            "latency_ns": str(
                100
                + process_id * 10
                + block_id * 2
                + operation_index
            ),
            "allocations": "0",
            "target_ok": "true",
            "checksum": f"sum-{process_id}-{block_id}",
        }
        for process_id in range(2)
        for block_id in range(2)
        for operation_index in range(4)
    ]


class TailLatencyTests(unittest.TestCase):
    def test_hierarchical_summary_reports_process_and_block_counts(self):
        result = summarize_tail_latency(
            rows(),
            resamples=100,
            seed=1,
        )["groups"]["mono/capture"]
        self.assertEqual(result["independent_processes"], 2)
        self.assertEqual(result["blocks"], 4)
        self.assertEqual(result["operations"], 16)
        self.assertEqual(result["target_failures"], 0)
        self.assertIn("p95_ns", result["latency"])
        self.assertIn(
            "p99_ns",
            result["latency"]["hierarchical_bootstrap_95_ci"],
        )

    def test_target_failures_are_counted_not_dropped(self):
        data = rows()
        data[0]["target_ok"] = "false"
        result = summarize_tail_latency(
            data,
            resamples=100,
            seed=1,
        )["groups"]["mono/capture"]
        self.assertEqual(result["target_failures"], 1)

    def test_single_process_is_rejected(self):
        data = [
            row for row in rows() if row["process_id"] == "p0"
        ]
        with self.assertRaises(ValueError):
            summarize_tail_latency(data, resamples=100)

    def test_single_block_per_process_is_rejected(self):
        data = [
            row for row in rows() if row["block_id"] == "b0"
        ]
        with self.assertRaises(ValueError):
            summarize_tail_latency(data, resamples=100)

    def test_duplicate_operation_identity_is_rejected(self):
        data = rows()
        data.append(dict(data[0]))
        with self.assertRaises(ValueError):
            summarize_tail_latency(data, resamples=100)


if __name__ == "__main__":
    unittest.main()
