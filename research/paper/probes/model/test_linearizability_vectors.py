"""Authored model-derived linearizability-vector controls. Not executed here."""

import unittest

from .linearizability_vectors import SCENARIOS, history_document


class LinearizabilityVectorTests(unittest.TestCase):
    def test_structural_oracle_partition_is_embedded_in_every_history(self):
        for name in SCENARIOS:
            with self.subTest(name=name):
                document = history_document(name)
                self.assertEqual(
                    set(document["worlds"]["W0"]["satisfies"]),
                    {"old-call", "old-direct"},
                )
                self.assertEqual(
                    set(document["worlds"]["W1"]["satisfies"]),
                    {"old-call"},
                )
                self.assertEqual(
                    document["initial_dependencies"],
                    ["old-call"],
                )

    def test_overlap_stale_publish_records_generation_race(self):
        document = history_document("overlap-stale-publish")
        operations = {op["id"]: op for op in document["operations"]}
        self.assertEqual(
            operations["register-old-direct"]["observed"],
            {"status": "accepted", "generation": 1},
        )
        self.assertEqual(
            operations["publish-W1-at-g0"]["observed"],
            {"status": "stale", "generation": 1},
        )
        self.assertEqual(
            document["expected_oracle_status"],
            "linearizable",
        )

    def test_publish_then_register_requires_rejection(self):
        document = history_document("publish-then-register-reject")
        register = document["operations"][1]
        self.assertEqual(
            register["observed"],
            {"status": "rejected", "generation": 1},
        )

    def test_overlapping_capture_may_observe_either_linearization_order(self):
        old = history_document("overlap-capture-old")
        new = history_document("overlap-capture-new")
        self.assertEqual(old["expected_oracle_status"], "linearizable")
        self.assertEqual(new["expected_oracle_status"], "linearizable")
        self.assertEqual(
            old["operations"][1]["observed"],
            {"world": "W0", "generation": 0},
        )
        self.assertEqual(
            new["operations"][1]["observed"],
            {"world": "W1", "generation": 1},
        )

    def test_completed_publish_then_old_capture_is_negative_control(self):
        document = history_document("broken-latest-capture")
        self.assertEqual(
            document["expected_oracle_status"],
            "nonlinearizable",
        )
        publish, capture = document["operations"]
        self.assertLess(publish["end"], capture["start"])
        self.assertEqual(
            capture["observed"],
            {"world": "W0", "generation": 0},
        )


if __name__ == "__main__":
    unittest.main()
