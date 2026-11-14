"""Authored P23 benchmark-preregistration controls. Not executed here."""

import unittest

from .benchmark_protocol import validate_protocol


def frozen_protocol():
    return {
        "template_only": False,
        "status": "FROZEN",
        "protocol_revision": "p23-v1",
        "frozen_at": "2026-11-14T10:00:00+03:00",
        "source_revision": "0123456789abcdef",
        "runtime_configuration": "release, capture enabled",
        "hardware_os_description": "fixed isolated host",
        "warmup_policy": "10000 untimed sends",
        "stopping_rule": "30 fixed process repetitions",
        "independent_processes_per_variant": 30,
        "block_definition": "1000 consecutive timed sends",
        "workloads": [
            {
                "workload_id": "mono-one-arm",
                "call_shape": "ordinary one-arm call",
                "receiver_pattern": "monomorphic",
                "argument_work": "fixed checksum computation",
                "target_oracle": "untimed exact target trace",
            }
        ],
        "variants": [
            {
                "variant_id": "capture",
                "description": "normal send-local capture",
                "semantic_difference": "none within claimed semantics",
                "optimization_policy": "production defaults",
            },
            {
                "variant_id": "reference",
                "description": "documented no-update reference path",
                "semantic_difference": "updates disabled",
                "optimization_policy": "production defaults",
            },
        ],
        "update_patterns": [
            "no-publication",
            "rare-compatible-updates",
        ],
        "allocation_counter": "full dispatch-path allocation counter",
        "memory_collection_boundary": "documented controlled collection",
        "instrumentation_policy": "target traces untimed; timing instrumentation disabled",
        "preregistered_effects": [
            {
                "metric": "warm-send ns/op",
                "comparison": "capture/reference",
                "analysis": "paired process-level ratio",
            }
        ],
        "unsupported_paths": [],
        "amendments": [],
    }


class BenchmarkProtocolTests(unittest.TestCase):
    def test_complete_frozen_protocol_is_valid(self):
        self.assertEqual(validate_protocol(frozen_protocol()), ())

    def test_template_is_not_measurement_authority(self):
        protocol = frozen_protocol()
        protocol["template_only"] = True
        self.assertIn(
            "template_only benchmark protocol is not frozen",
            validate_protocol(protocol),
        )

    def test_requires_multiple_independent_processes(self):
        protocol = frozen_protocol()
        protocol["independent_processes_per_variant"] = 1
        self.assertIn(
            "independent_processes_per_variant must be an integer >= 2",
            validate_protocol(protocol),
        )

    def test_duplicate_workload_identity_is_rejected(self):
        protocol = frozen_protocol()
        protocol["workloads"].append(dict(protocol["workloads"][0]))
        self.assertIn(
            "duplicate workloads identity: mono-one-arm",
            validate_protocol(protocol),
        )

    def test_variant_semantic_difference_must_be_explicit(self):
        protocol = frozen_protocol()
        protocol["variants"][0]["semantic_difference"] = ""
        self.assertIn(
            "variants[0] missing semantic_difference",
            validate_protocol(protocol),
        )


if __name__ == "__main__":
    unittest.main()
