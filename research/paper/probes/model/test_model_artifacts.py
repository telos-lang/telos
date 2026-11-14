"""Authored codec/generator/shrinker controls. Intentionally not executed here."""

import dataclasses
import unittest

from .checker import (
    AbsentDependency,
    FinalDependency,
    InlineDependency,
    validate_candidate,
)
from .codec import ModelVector, dumps, loads
from .core import RouteKey
from .projection import BindingMetadata
from .generators import generate_chain_case
from .scenarios import build_paper_scenario
from .shrink import greedy_shrink


class ModelArtifactTests(unittest.TestCase):
    def test_canonical_vector_round_trip(self):
        scenario = build_paper_scenario()
        vector = ModelVector(
            world=scenario.safe_candidate,
            metadata=scenario.safe_metadata,
            dependencies=scenario.initial_configuration.root.all_dependencies(),
        )
        payload = dumps(vector)
        decoded = loads(payload)
        self.assertEqual(decoded, vector)
        self.assertEqual(dumps(decoded), payload)


    def test_absence_dependency_round_trips_through_vector_codec(self):
        scenario = build_paper_scenario()
        absent = AbsentDependency(
            cert_id="absent-vector",
            route=RouteKey("Socket", "missing"),
        )
        vector = ModelVector(
            world=scenario.initial_configuration.root.current.semantic,
            metadata=scenario.safe_metadata,
            dependencies=(
                scenario.initial_configuration.root.all_dependencies()
                + (absent,)
            ),
        )
        self.assertEqual(loads(dumps(vector)), vector)

    def test_inline_and_final_dependencies_round_trip(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        call = scenario.old_caller.dependencies[0].exact_domain[-1]
        binding = current.resolved.resolve_exact(call)
        self.assertIsNotNone(binding)
        assert binding is not None

        inline = InlineDependency(
            cert_id="inline-vector",
            exact_call=call,
            binding_id=binding.binding_id,
            body_id=binding.body_id,
            body_digest=binding.body_digest,
            inline_digest="inline-v1",
        )
        final = FinalDependency.emit(
            current.semantic,
            cert_id="final-vector",
            receiver_bound="Animal",
            selector="describe",
        )
        vector = ModelVector(
            world=current.semantic,
            metadata=(
                BindingMetadata(
                    binding_id=binding.binding_id,
                    body_id=binding.body_id,
                    body_digest=binding.body_digest,
                    inline_digest="inline-v1",
                ),
            ),
            dependencies=(
                scenario.old_caller.dependencies[0],
                inline,
                final,
            ),
        )
        self.assertEqual(loads(dumps(vector)), vector)

    def test_unknown_vector_schema_is_rejected(self):
        with self.assertRaises(ValueError):
            loads('{"schema":"wrong","version":1,"world":{},"metadata":[],"dependencies":[]}')

    def test_generated_chain_cases_are_candidate_inputs(self):
        for seed in range(8):
            with self.subTest(seed=seed):
                case = generate_chain_case(seed)
                result = validate_candidate(
                    case.world,
                    case.metadata,
                    (case.certificate,),
                )
                self.assertTrue(result.decision.accepted)

    def test_generator_declaration_order_does_not_change_semantic_acceptance(self):
        left = generate_chain_case(1)
        right = generate_chain_case(2)
        self.assertEqual(left.graph, right.graph)
        # cert_id embeds the generator seed; compare everything else.
        self.assertEqual(
            dataclasses.replace(left.certificate, cert_id="cert"),
            dataclasses.replace(right.certificate, cert_id="cert"),
        )

        left_result = validate_candidate(
            left.world,
            left.metadata,
            (left.certificate,),
        )
        right_result = validate_candidate(
            right.world,
            right.metadata,
            (right.certificate,),
        )
        self.assertEqual(left_result.decision, right_result.decision)
        self.assertTrue(left_result.decision.accepted)

    def test_greedy_shrinker_retains_only_interesting_structure(self):
        scenario = build_paper_scenario()
        vector = ModelVector(
            world=scenario.safe_candidate,
            metadata=scenario.safe_metadata,
            dependencies=scenario.initial_configuration.root.all_dependencies(),
        )

        def interesting(candidate):
            return (
                len(candidate.dependencies) >= 1
                and len(candidate.metadata) >= 1
                and len(candidate.world.entries) >= 1
            )

        shrunk = greedy_shrink(vector, interesting)
        self.assertEqual(len(shrunk.dependencies), 1)
        self.assertEqual(len(shrunk.metadata), 1)
        self.assertEqual(len(shrunk.world.entries), 1)


if __name__ == "__main__":
    unittest.main()
