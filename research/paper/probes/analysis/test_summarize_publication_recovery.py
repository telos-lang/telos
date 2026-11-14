"""Unrun controls for P23 publication-recovery summaries."""

import unittest

from summarize_publication_recovery import summarize_publication_recovery


def rows():
    return [
        {
            "scenario": "rare-update",
            "variant": "capture",
            "process_id": f"p{process_id}",
            "publication_id": f"pub-{process_id}",
            "commit_pause_ns": str(500 + process_id * 10),
            "send_index_after_publish": str(send_index),
            "send_latency_ns": str(200 - send_index * 10 + process_id),
            "cache_hit": "false" if send_index == 0 else "true",
            "target_ok": "true",
        }
        for process_id in range(2)
        for send_index in range(3)
    ]


class PublicationRecoveryTests(unittest.TestCase):
    def test_commit_pause_and_recovery_curve_are_separate(self):
        result = summarize_publication_recovery(
            rows()
        )["groups"]["rare-update/capture"]
        self.assertEqual(result["independent_processes"], 2)
        self.assertEqual(result["publications"], 2)
        self.assertEqual(
            result["recovery_curve_by_send_index"]["0"]["cache_hit_rate"],
            0.0,
        )
        self.assertEqual(
            result["recovery_curve_by_send_index"]["1"]["cache_hit_rate"],
            1.0,
        )

    def test_target_failure_remains_visible(self):
        data = rows()
        data[0]["target_ok"] = "false"
        result = summarize_publication_recovery(
            data
        )["groups"]["rare-update/capture"]
        self.assertEqual(result["target_failures"], 1)

    def test_inconsistent_pause_for_one_publication_is_rejected(self):
        data = rows()
        data[1]["commit_pause_ns"] = "999"
        with self.assertRaises(ValueError):
            summarize_publication_recovery(data)

    def test_single_process_is_rejected(self):
        data = [
            row for row in rows() if row["process_id"] == "p0"
        ]
        with self.assertRaises(ValueError):
            summarize_publication_recovery(data)


if __name__ == "__main__":
    unittest.main()
