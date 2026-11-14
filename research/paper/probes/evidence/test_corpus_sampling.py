"""Authored deterministic corpus-sampling controls. Not executed here."""

import unittest

from .corpus_protocol import validate_protocol
from .corpus_sampling import (
    sample_candidates,
    validate_candidate_manifest,
)
from .test_corpus_protocol import frozen_protocol


def manifest():
    return {
        "schema": 1,
        "enumeration_id": "example-enumeration-v1",
        "candidates": [
            {
                "candidate_id": f"c{index}",
                "repository": "example/repo",
                "parent_revision": f"p{index}",
                "candidate_revision": f"q{index}",
                "logical_change_id": f"l{index}",
            }
            for index in range(5)
        ],
    }


class CorpusSamplingTests(unittest.TestCase):
    def test_manifest_validation_accepts_unique_revision_pairs(self):
        self.assertEqual(
            validate_candidate_manifest(manifest()),
            (),
        )

    def test_seeded_sample_is_deterministic(self):
        protocol = frozen_protocol()
        self.assertEqual(validate_protocol(protocol), ())
        first = sample_candidates(protocol, manifest())
        second = sample_candidates(protocol, manifest())
        self.assertEqual(first, second)
        self.assertEqual(first["sample_size"], 2)
        self.assertEqual(first["population_size"], 5)

    def test_all_mode_preserves_complete_enumerated_population(self):
        protocol = frozen_protocol()
        protocol["sampling"] = {
            "mode": "all",
            "seed": None,
            "size": None,
            "stopping_rule": "enumerate all",
        }
        result = sample_candidates(protocol, manifest())
        self.assertEqual(result["sample_size"], 5)
        self.assertEqual(
            [row["candidate_id"] for row in result["candidates"]],
            ["c0", "c1", "c2", "c3", "c4"],
        )

    def test_sample_larger_than_population_is_refused(self):
        protocol = frozen_protocol()
        protocol["sampling"]["size"] = 99
        with self.assertRaises(ValueError):
            sample_candidates(protocol, manifest())

    def test_duplicate_candidate_identity_is_rejected(self):
        data = manifest()
        data["candidates"][1]["candidate_id"] = "c0"
        errors = validate_candidate_manifest(data)
        self.assertIn("duplicate candidate_id: c0", errors)

    def test_repository_outside_frozen_protocol_is_refused(self):
        data = manifest()
        data["candidates"][0]["repository"] = "other/repo"
        with self.assertRaises(ValueError):
            sample_candidates(frozen_protocol(), data)


if __name__ == "__main__":
    unittest.main()
