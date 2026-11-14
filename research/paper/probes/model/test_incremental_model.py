"""Authored structural incremental-validation controls. Not executed here."""

import unittest

from .checker import AbsentDependency, DirectDependency, validate_candidate
from .core import RouteEntry, RouteKey
from .decisions import DecisionKind, ReasonCode
from .incremental import validate_candidate_incremental
from .projection import BindingMetadata
from .scenarios import build_paper_scenario
from .semantic import ExactCall


class StructuralIncrementalTests(unittest.TestCase):
    def assert_equivalent(self, full, incremental):
        self.assertEqual(full.decision.kind, incremental.decision.kind)
        self.assertEqual(full.decision.reasons, incremental.decision.reasons)
        if full.decision.accepted:
            self.assertIsNotNone(full.world)
            self.assertIsNotNone(incremental.world)
            self.assertEqual(full.world, incremental.world)

    def test_safe_specialization_matches_full_validation(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        dependencies = scenario.initial_configuration.root.all_dependencies()

        full = validate_candidate(
            scenario.safe_candidate,
            scenario.safe_metadata,
            dependencies,
            current=current,
        )
        incremental = validate_candidate_incremental(
            current,
            scenario.safe_candidate,
            scenario.safe_metadata,
            dependencies,
        )
        self.assert_equivalent(full, incremental)
        self.assertTrue(full.decision.accepted)

    def test_widening_rejection_matches_full_validation(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        dependencies = scenario.initial_configuration.root.all_dependencies()

        full = validate_candidate(
            scenario.widening_candidate,
            scenario.widening_metadata,
            dependencies,
            current=current,
        )
        incremental = validate_candidate_incremental(
            current,
            scenario.widening_candidate,
            scenario.widening_metadata,
            dependencies,
        )
        self.assert_equivalent(full, incremental)
        self.assertEqual(full.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.RESULT_WIDENING.value,
            full.decision.reasons,
        )

    def test_unrelated_route_edit_needs_no_dependency_recheck(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        dependencies = scenario.initial_configuration.root.all_dependencies()
        base = current.semantic

        candidate = type(base)(
            graph=base.graph,
            entries=base.entries
            + (RouteEntry(RouteKey("Socket", "unrelated"), ()),),
            generic_descriptors=base.generic_descriptors,
            world_id="W-unrelated",
        )

        # Metadata need only cover active projected calls, not the unrelated
        # route, because no retained dependency can resolve through it.
        old_row = current.resolved.row_for_exact(
            ExactCall("Animal", "describe", (), None)
        )
        self.assertIsNotNone(old_row)
        assert old_row is not None
        metadata = (
            BindingMetadata(
                old_row.binding.binding_id,
                old_row.binding.body_id,
                old_row.binding.body_digest,
                old_row.binding.inline_digest,
            ),
        )

        full = validate_candidate(
            candidate,
            metadata,
            dependencies,
            current=current,
        )
        incremental = validate_candidate_incremental(
            current,
            candidate,
            metadata,
            dependencies,
        )
        self.assert_equivalent(full, incremental)
        self.assertTrue(full.decision.accepted)

    def test_direct_metadata_change_is_rechecked_without_route_change(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        call = ExactCall("Dog", "describe", (), None)
        binding = current.resolved.resolve_exact(call)
        self.assertIsNotNone(binding)
        assert binding is not None

        direct = DirectDependency(
            cert_id="direct-dog-describe",
            exact_call=call,
            binding_id=binding.binding_id,
            body_id=binding.body_id,
            body_digest=binding.body_digest,
            inline_digest=binding.inline_digest,
        )
        dependencies = (
            scenario.initial_configuration.root.all_dependencies() + (direct,)
        )

        changed_metadata = (
            BindingMetadata(
                binding_id=binding.binding_id,
                body_id=binding.body_id,
                body_digest="changed-body-digest",
                inline_digest=binding.inline_digest,
            ),
        )

        full = validate_candidate(
            current.semantic,
            changed_metadata,
            dependencies,
            current=current,
        )
        incremental = validate_candidate_incremental(
            current,
            current.semantic,
            changed_metadata,
            dependencies,
        )
        self.assert_equivalent(full, incremental)
        self.assertEqual(full.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.DIRECT_BODY_CHANGED.value,
            full.decision.reasons,
        )


    def test_negative_lookup_insertion_invalidates_full_and_incremental(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        absent = AbsentDependency(
            cert_id="absent-socket-new-selector",
            route=RouteKey("Socket", "newSelector"),
        )
        dependencies = (
            scenario.initial_configuration.root.all_dependencies() + (absent,)
        )
        base = current.semantic
        candidate = type(base)(
            graph=base.graph,
            entries=base.entries
            + (RouteEntry(RouteKey("Socket", "newSelector"), ()),),
            generic_descriptors=base.generic_descriptors,
            world_id="W-negative-invalidated",
        )

        old_row = current.resolved.row_for_exact(
            ExactCall("Animal", "describe", (), None)
        )
        self.assertIsNotNone(old_row)
        assert old_row is not None
        metadata = (
            BindingMetadata(
                old_row.binding.binding_id,
                old_row.binding.body_id,
                old_row.binding.body_digest,
                old_row.binding.inline_digest,
            ),
        )

        full = validate_candidate(
            candidate,
            metadata,
            dependencies,
            current=current,
        )
        incremental = validate_candidate_incremental(
            current,
            candidate,
            metadata,
            dependencies,
        )
        self.assert_equivalent(full, incremental)
        self.assertEqual(full.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ABSENCE_INVALIDATED.value,
            full.decision.reasons,
        )


if __name__ == "__main__":
    unittest.main()
