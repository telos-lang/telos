"""Authored corpus-funnel statistical controls. Intentionally not executed here."""

import unittest

from summarize_corpus import summarize_corpus, wilson_interval


def rows():
    base = [
        {
            "candidate_id": "c1",
            "repository": "example/repo",
            "parent_revision": "p1",
            "candidate_revision": "q1",
            "logical_change_id": "l1",
            "eligibility": "behavior-only",
            "exclusion_reason": "",
            "reviewer_classification": "behavior-only",
            "policy": "semantic-certificate",
            "verdict": "accepted",
            "rejection_layer": "",
            "reason": "",
            "raw_evidence_path": "/tmp/c1.json",
        },
        {
            "candidate_id": "c2",
            "repository": "example/repo",
            "parent_revision": "p2",
            "candidate_revision": "q2",
            "logical_change_id": "l2",
            "eligibility": "behavior-only",
            "exclusion_reason": "",
            "reviewer_classification": "behavior-only",
            "policy": "semantic-certificate",
            "verdict": "unavailable",
            "rejection_layer": "build",
            "reason": "old revision does not build",
            "raw_evidence_path": "/tmp/c2.json",
        },
        {
            "candidate_id": "c3",
            "repository": "example/repo",
            "parent_revision": "p3",
            "candidate_revision": "q3",
            "logical_change_id": "l3",
            "eligibility": "new-type-hierarchy",
            "exclusion_reason": "outside fixed core",
            "reviewer_classification": "new-type-hierarchy",
            "policy": "semantic-certificate",
            "verdict": "outside-model",
            "rejection_layer": "scope",
            "reason": "type universe changed",
            "raw_evidence_path": "/tmp/c3.json",
        },
        {
            "candidate_id": "c1",
            "repository": "example/repo",
            "parent_revision": "p1",
            "candidate_revision": "q1",
            "logical_change_id": "l1",
            "eligibility": "behavior-only",
            "exclusion_reason": "",
            "reviewer_classification": "behavior-only",
            "policy": "signature-only",
            "verdict": "accepted",
            "rejection_layer": "",
            "reason": "",
            "raw_evidence_path": "/tmp/c1-signature.json",
        },
    ]
    return base


class CorpusSummaryTests(unittest.TestCase):
    def test_unavailable_records_remain_in_funnel(self):
        result = summarize_corpus(rows())
        self.assertEqual(result["sampled_commit_candidates"], 3)
        self.assertEqual(result["behavior_only_candidates"], 2)
        self.assertEqual(
            result["replayable_behavior_only_candidates"],
            1,
        )
        self.assertEqual(
            result["accepted_behavior_only_candidates"],
            1,
        )
        self.assertEqual(result["verdict_counts"]["unavailable"], 1)
        self.assertTrue(result["unavailable_records_remain_in_funnel"])

    def test_policy_filter_does_not_change_sample_denominator(self):
        result = summarize_corpus(rows(), policy="signature-only")
        self.assertEqual(result["sampled_commit_candidates"], 3)
        self.assertEqual(result["policy_candidate_rows"], 1)

    def test_duplicate_candidate_policy_row_is_rejected(self):
        data = rows()
        data.append(dict(data[0]))
        with self.assertRaises(ValueError):
            summarize_corpus(data)

    def test_rejection_requires_reason(self):
        data = rows()
        data[1]["reason"] = ""
        with self.assertRaises(ValueError):
            summarize_corpus(data)

    def test_wilson_interval_handles_boundary_counts(self):
        zero = wilson_interval(0, 10)
        full = wilson_interval(10, 10)
        self.assertIsNotNone(zero)
        self.assertIsNotNone(full)
        assert zero is not None and full is not None
        self.assertEqual(zero[0], 0.0)
        self.assertEqual(full[1], 1.0)
        self.assertLess(zero[1], 0.5)
        self.assertGreater(full[0], 0.5)

    def test_zero_denominator_has_no_interval(self):
        self.assertIsNone(wilson_interval(0, 0))


if __name__ == "__main__":
    unittest.main()
