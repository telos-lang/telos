"""Unrun controls for retention-aware P23 memory summaries."""

import unittest

from summarize_memory import summarize_memory


def rows():
    result = []
    for process_id in range(2):
        for sample_index in range(2):
            result.append(
                {
                    "scenario": "frozen-handles",
                    "variant": "capture",
                    "process_id": f"p{process_id}",
                    "sample_index": str(sample_index),
                    "collection_boundary": (
                        "before-release"
                        if sample_index == 0
                        else "after-release"
                    ),
                    "retained_worlds": "1" if sample_index == 0 else "0",
                    "retained_frames": "0",
                    "retained_exact_handles": (
                        "1" if sample_index == 0 else "0"
                    ),
                    "retained_family_snapshots": "0",
                    "retained_proxies": "0",
                    "retained_native_callbacks": "0",
                    "shared_immutable_bytes": "100",
                    "candidate_private_bytes": "0",
                    "current_world_bytes": "200",
                    "retired_reachable_bytes": (
                        "300" if sample_index == 0 else "0"
                    ),
                    "unreachable_uncollected_bytes": "0",
                }
            )
    return result


class MemorySummaryTests(unittest.TestCase):
    def test_retired_reachable_bytes_remain_separate_category(self):
        result = summarize_memory(
            rows()
        )["groups"]["frozen-handles/capture"]
        category = result["byte_categories"]["retired_reachable_bytes"]
        self.assertEqual(category["peak_per_process_median"], 300)
        self.assertEqual(category["final_per_process_median"], 0)
        self.assertIn(
            "retired_reachable_bytes",
            result["scope"],
        )

    def test_final_root_counts_reflect_release(self):
        result = summarize_memory(
            rows()
        )["groups"]["frozen-handles/capture"]
        self.assertEqual(
            result["final_retention_roots"]["retained_exact_handles"]["max"],
            0,
        )

    def test_negative_bytes_are_rejected(self):
        data = rows()
        data[0]["retired_reachable_bytes"] = "-1"
        with self.assertRaises(ValueError):
            summarize_memory(data)

    def test_single_process_is_rejected(self):
        data = [
            row for row in rows() if row["process_id"] == "p0"
        ]
        with self.assertRaises(ValueError):
            summarize_memory(data)


if __name__ == "__main__":
    unittest.main()
