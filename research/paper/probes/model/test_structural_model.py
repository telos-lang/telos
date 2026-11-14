"""Authored structural-model controls. Intentionally not executed here."""

import unittest

from .checker import AbsentDependency, check_semantic_call, validate_candidate
from .core import RouteEntry, RouteKey
from .decisions import DecisionKind, ReasonCode, WorkBudget
from .mutations import (
    drop_encoded_domain_member,
    drop_exact_domain_member,
    duplicate_binding_metadata,
)
from .projection import project_world
from .scenarios import build_paper_scenario, paper_graph
from .semantic import ExactCall, StructuralCallCert, encode_exact_call


class StructuralModelTests(unittest.TestCase):
    def test_exact_call_encoding_preserves_structural_boundaries(self):
        left = ExactCall("a", "bc", ("d", "ef"), None)
        right = ExactCall("ab", "c", ("de", "f"), None)
        self.assertNotEqual(encode_exact_call(left), encode_exact_call(right))

    def test_emitted_certificate_retains_exact_and_encoded_domains(self):
        graph = paper_graph()
        cert = StructuralCallCert.emit(
            graph,
            cert_id="call",
            receiver_bound="Animal",
            selector="describe",
            argument_bounds=(),
            generic=None,
            result_bound="Text",
        )
        self.assertEqual(
            cert.exact_domain,
            (
                ExactCall("Animal", "describe", (), None),
                ExactCall("Dog", "describe", (), None),
            ),
        )
        self.assertEqual(
            cert.encoded_domain,
            tuple(encode_exact_call(call) for call in cert.exact_domain),
        )
        self.assertEqual(cert.formation_errors(graph), ())

    def test_exact_domain_omission_is_not_trusted(self):
        scenario = build_paper_scenario()
        graph = scenario.initial_configuration.root.current.semantic.graph
        cert = scenario.old_caller.dependencies[0]
        broken = drop_exact_domain_member(cert)
        self.assertIn(
            ReasonCode.CERT_EXACT_DOMAIN_MISMATCH.value,
            broken.formation_errors(graph),
        )

    def test_encoded_domain_omission_is_not_trusted(self):
        scenario = build_paper_scenario()
        graph = scenario.initial_configuration.root.current.semantic.graph
        cert = scenario.old_caller.dependencies[0]
        broken = drop_encoded_domain_member(cert)
        self.assertIn(
            ReasonCode.CERT_ENCODED_DOMAIN_MISMATCH.value,
            broken.formation_errors(graph),
        )

    def test_zero_budget_is_unknown_never_accept(self):
        scenario = build_paper_scenario()
        cert = scenario.old_caller.dependencies[0]
        result = check_semantic_call(
            scenario.initial_configuration.root.current.semantic,
            cert,
            WorkBudget(remaining=0),
        )
        self.assertEqual(result.kind, DecisionKind.UNKNOWN)
        self.assertIn(ReasonCode.RESOURCE_EXHAUSTED.value, result.reasons)

    def test_duplicate_binding_metadata_fails_projection(self):
        scenario = build_paper_scenario()
        cert = scenario.old_caller.dependencies[0]
        duplicated = duplicate_binding_metadata(
            scenario.safe_metadata,
            "describe-old-binding",
        )
        result = project_world(
            scenario.safe_candidate,
            duplicated,
            cert.exact_domain,
        )
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.PROJECTION_BINDING_METADATA_DUPLICATE.value,
            result.decision.reasons,
        )

    def test_safe_projection_retains_selected_row_provenance(self):
        scenario = build_paper_scenario()
        dependencies = scenario.initial_configuration.root.all_dependencies()
        validated = validate_candidate(
            scenario.safe_candidate,
            scenario.safe_metadata,
            dependencies,
            current=scenario.initial_configuration.root.current,
        )
        self.assertTrue(validated.decision.accepted)
        self.assertIsNotNone(validated.world)
        assert validated.world is not None

        dog_call = ExactCall("Dog", "describe", (), None)
        row = validated.world.resolved.row_for_exact(dog_call)
        self.assertIsNotNone(row)
        assert row is not None
        self.assertEqual(row.exact_call, dog_call)
        self.assertEqual(row.binding.arm_id, "describe-dog-arm")
        self.assertEqual(row.binding.binding_id, "describe-dog-binding")
        self.assertEqual(row.binding.body_id, "describe-dog-body")
        self.assertEqual(row.binding.receiver_bound, "Dog")
        self.assertEqual(row.binding.argument_bounds, ())
        self.assertEqual(row.binding.result, "DogText")


    def test_absence_dependency_accepts_only_while_route_key_is_missing(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        absent = AbsentDependency(
            cert_id="absent-new-selector",
            route=RouteKey("Socket", "newSelector"),
        )
        accepted = validate_candidate(
            current.semantic,
            (),
            (absent,),
            current=current,
        )
        self.assertTrue(accepted.decision.accepted)

        candidate = type(current.semantic)(
            graph=current.semantic.graph,
            entries=current.semantic.entries
            + (RouteEntry(RouteKey("Socket", "newSelector"), ()),),
            generic_descriptors=current.semantic.generic_descriptors,
            world_id="W-absence-invalidated",
        )
        rejected = validate_candidate(
            candidate,
            (),
            (absent,),
            current=current,
        )
        self.assertEqual(rejected.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ABSENCE_INVALIDATED.value,
            rejected.decision.reasons,
        )

    def test_widening_candidate_is_rejected_by_retained_call(self):
        scenario = build_paper_scenario()
        result = validate_candidate(
            scenario.widening_candidate,
            scenario.widening_metadata,
            scenario.initial_configuration.root.all_dependencies(),
            current=scenario.initial_configuration.root.current,
        )
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.RESULT_WIDENING.value,
            result.decision.reasons,
        )


if __name__ == "__main__":
    unittest.main()
