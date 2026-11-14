"""Authored portable research-artifact controls. Intentionally not executed here."""

import json
import unittest

from .artifact import (
    ArtifactLimits,
    ResearchArtifact,
    dumps_artifact,
    loads_artifact,
    recompute_integrity,
    to_document,
)
from .decisions import DecisionKind, ReasonCode
from .projection import BindingMetadata
from .scenarios import build_paper_scenario


def initial_artifact():
    scenario = build_paper_scenario()
    configuration = scenario.initial_configuration

    metadata = []
    seen = set()
    for row in configuration.root.current.resolved.rows:
        binding = row.binding
        if binding.binding_id in seen:
            continue
        seen.add(binding.binding_id)
        metadata.append(
            BindingMetadata(
                binding_id=binding.binding_id,
                body_id=binding.body_id,
                body_digest=binding.body_digest,
                inline_digest=binding.inline_digest,
            )
        )

    return ResearchArtifact(
        artifact_id="paper-W0-artifact",
        module_id="paper.example",
        world=configuration.root.current.semantic,
        metadata=tuple(metadata),
        bodies=configuration.bodies,
        registrations=configuration.root.registry,
    )


def encoded(document):
    return json.dumps(
        document,
        sort_keys=True,
        separators=(",", ":"),
    )


class ArtifactModelTests(unittest.TestCase):
    def test_source_free_round_trip_rebuilds_checked_root(self):
        artifact = initial_artifact()
        result = loads_artifact(dumps_artifact(artifact))
        self.assertTrue(result.decision.accepted)
        self.assertIsNotNone(result.loaded)
        assert result.loaded is not None
        self.assertEqual(result.loaded.artifact, artifact)
        self.assertEqual(
            result.loaded.root.current.semantic,
            artifact.world,
        )
        self.assertEqual(result.loaded.source_fallback_count, 0)
        self.assertEqual(result.loaded.compiler_invocation_count, 0)

    def test_unknown_schema_version_is_rejected(self):
        document = to_document(initial_artifact())
        document["version"] = 999
        document = recompute_integrity(document)
        result = loads_artifact(encoded(document))
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ARTIFACT_SCHEMA_UNSUPPORTED.value,
            result.decision.reasons,
        )

    def test_missing_registration_section_is_malformed(self):
        document = to_document(initial_artifact())
        del document["registrations"]
        document = recompute_integrity(document)
        result = loads_artifact(encoded(document))
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ARTIFACT_MALFORMED.value,
            result.decision.reasons,
        )

    def test_stripped_body_send_certificate_is_detected_even_after_rehash(self):
        document = to_document(initial_artifact())
        caller = next(
            body
            for body in document["bodies"]
            if body["body_id"] == "report-body"
        )
        self.assertGreater(len(caller["dependencies"]), 0)
        caller["dependencies"] = []
        document = recompute_integrity(document)

        result = loads_artifact(encoded(document))
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ARTIFACT_DEPENDENCY_INCOMPLETE.value,
            result.decision.reasons,
        )

    def test_stripped_registration_dependency_is_detected_after_rehash(self):
        document = to_document(initial_artifact())
        registration = next(
            registration
            for registration in document["registrations"]
            if registration["code_id"] == "report-code"
        )
        self.assertGreater(len(registration["dependencies"]), 0)
        registration["dependencies"] = []
        document = recompute_integrity(document)

        result = loads_artifact(encoded(document))
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ARTIFACT_DEPENDENCY_INCOMPLETE.value,
            result.decision.reasons,
        )

    def test_registered_but_unselected_body_is_retyped_on_load(self):
        document = to_document(initial_artifact())
        caller = next(
            body
            for body in document["bodies"]
            if body["body_id"] == "report-body"
        )
        caller["result_bound"] = "Socket"
        document = recompute_integrity(document)

        result = loads_artifact(encoded(document))
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.BODY_NOT_TYPED.value,
            result.decision.reasons,
        )

    def test_duplicate_body_identity_is_rejected_after_rehash(self):
        document = to_document(initial_artifact())
        document["bodies"].append(dict(document["bodies"][0]))
        document = recompute_integrity(document)

        result = loads_artifact(encoded(document))
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ARTIFACT_DUPLICATE_ID.value,
            result.decision.reasons,
        )

    def test_body_payload_tampering_without_body_rehash_is_detected(self):
        document = to_document(initial_artifact())
        document["bodies"][0]["body_digest"] = "forged-body-digest"
        document = recompute_integrity(
            document,
            recompute_body_digests=False,
        )

        result = loads_artifact(encoded(document))
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ARTIFACT_DIGEST_MISMATCH.value,
            result.decision.reasons,
        )

    def test_explicit_body_limit_refuses_before_visibility(self):
        artifact = initial_artifact()
        result = loads_artifact(
            dumps_artifact(artifact),
            limits=ArtifactLimits(max_bodies=1),
        )
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ARTIFACT_TOO_LARGE.value,
            result.decision.reasons,
        )

    def test_byte_limit_refuses_oversized_payload(self):
        payload = dumps_artifact(initial_artifact())
        result = loads_artifact(
            payload,
            limits=ArtifactLimits(max_bytes=1),
        )
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ARTIFACT_TOO_LARGE.value,
            result.decision.reasons,
        )


if __name__ == "__main__":
    unittest.main()
