"""Authored P21 preregistration controls. Intentionally not executed here."""

import unittest

from .corpus_protocol import validate_protocol


def frozen_protocol():
    return {
        "template_only": False,
        "status": "FROZEN",
        "protocol_revision": "protocol-v1",
        "frozen_at": "2026-11-14T10:00:00+03:00",
        "research_question": "How permissive is semantic admission?",
        "primary_endpoint": "accepted/replayable behavior-only updates",
        "repositories": ["example/repo"],
        "revision_ranges": [
            {
                "repository": "example/repo",
                "start_revision": "a0",
                "end_revision": "b0",
            }
        ],
        "parent_merge_policy": "first-parent non-merge commits only",
        "enumeration_procedure": "enumerate all parent-child pairs before sampling",
        "sampling": {
            "mode": "seeded-random",
            "seed": 314159,
            "size": 2,
            "stopping_rule": "fixed sample size; no optional stopping",
        },
        "eligibility_rule": "P20 fixed-universe behavior-only classifier",
        "logical_change_deduplication": "preserve commit rows; group explicit logical_change_id",
        "review": {
            "reviewers": ["reviewer-a", "reviewer-b"],
            "blinded_to_gate_outcomes": True,
            "double_review_fraction": 0.25,
            "adjudication_procedure": "resolve disagreement before gate outcomes are revealed",
        },
        "policies": [
            "semantic-certificate",
            "reject-relevant-change",
            "signature-only",
            "recompile-recheck",
        ],
        "workloads_and_retained_roots": "frozen old-caller workload and retained roots",
        "hypotheses": [],
        "practical_thresholds": [],
        "unavailable_timeout_handling": "retain unavailable/timeouts with reason",
        "amendments": [],
    }


class CorpusProtocolTests(unittest.TestCase):
    def test_complete_frozen_protocol_is_valid(self):
        self.assertEqual(validate_protocol(frozen_protocol()), ())

    def test_template_cannot_authorize_sampling(self):
        protocol = frozen_protocol()
        protocol["template_only"] = True
        errors = validate_protocol(protocol)
        self.assertIn(
            "template_only protocol is not frozen for sampling",
            errors,
        )

    def test_unblinded_review_is_rejected(self):
        protocol = frozen_protocol()
        protocol["review"]["blinded_to_gate_outcomes"] = False
        self.assertIn(
            "review.blinded_to_gate_outcomes must be true for the frozen protocol",
            validate_protocol(protocol),
        )

    def test_random_sampling_requires_seed_and_positive_size(self):
        protocol = frozen_protocol()
        protocol["sampling"]["seed"] = None
        protocol["sampling"]["size"] = 0
        errors = validate_protocol(protocol)
        self.assertIn(
            "seeded-random sampling requires integer seed",
            errors,
        )
        self.assertIn(
            "seeded-random sampling requires positive size",
            errors,
        )


if __name__ == "__main__":
    unittest.main()
