"""Authored optimization-assumption controls. Intentionally not executed here."""

import unittest
from dataclasses import replace

from .checker import (
    DirectDependency,
    FinalDependency,
    InlineDependency,
    validate_candidate,
)
from .core import DispatchWorld, RouteEntry, RouteKey
from .decisions import DecisionKind, ReasonCode
from .incremental import validate_candidate_incremental
from .projection import BindingMetadata
from .scenarios import build_paper_scenario
from .semantic import ExactCall


class OptimizationAssumptionTests(unittest.TestCase):
    def test_compatible_specialization_preserves_call_but_breaks_direct_target(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        call = ExactCall("Dog", "describe", (), None)
        old = current.resolved.resolve_exact(call)
        self.assertIsNotNone(old)
        assert old is not None

        direct = DirectDependency(
            cert_id="direct-dog",
            exact_call=call,
            binding_id=old.binding_id,
            body_id=old.body_id,
            body_digest=old.body_digest,
        )
        dependencies = (
            scenario.initial_configuration.root.all_dependencies()
            + (direct,)
        )

        result = validate_candidate(
            scenario.safe_candidate,
            scenario.safe_metadata,
            dependencies,
            current=current,
        )
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.DIRECT_BINDING_CHANGED.value,
            result.decision.reasons,
        )

    def test_same_semantic_target_body_replacement_is_call_compatible_but_not_direct(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        call = ExactCall("Dog", "describe", (), None)
        old = current.resolved.resolve_exact(call)
        self.assertIsNotNone(old)
        assert old is not None

        changed_metadata = (
            BindingMetadata(
                binding_id=old.binding_id,
                body_id=old.body_id,
                body_digest="replacement-digest",
                inline_digest=old.inline_digest,
            ),
        )
        calls = scenario.initial_configuration.root.all_dependencies()

        call_only = validate_candidate(
            current.semantic,
            changed_metadata,
            calls,
            current=current,
        )
        self.assertTrue(call_only.decision.accepted)

        direct = DirectDependency(
            cert_id="direct-body",
            exact_call=call,
            binding_id=old.binding_id,
            body_id=old.body_id,
            body_digest=old.body_digest,
        )
        exact = validate_candidate(
            current.semantic,
            changed_metadata,
            calls + (direct,),
            current=current,
        )
        self.assertEqual(exact.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.DIRECT_BODY_CHANGED.value,
            exact.decision.reasons,
        )

    def test_inline_content_has_independent_assumption(self):
        scenario = build_paper_scenario()
        base = scenario.initial_configuration.root.current
        calls = scenario.initial_configuration.root.all_dependencies()
        old_row = base.resolved.row_for_exact(
            ExactCall("Dog", "describe", (), None)
        )
        self.assertIsNotNone(old_row)
        assert old_row is not None

        inline_v1_metadata = (
            BindingMetadata(
                binding_id=old_row.binding.binding_id,
                body_id=old_row.binding.body_id,
                body_digest=old_row.binding.body_digest,
                inline_digest="inline-v1",
            ),
        )
        current_with_inline = validate_candidate(
            base.semantic,
            inline_v1_metadata,
            calls,
            current=base,
            resolved_world_id="W0-inline",
        )
        self.assertTrue(current_with_inline.decision.accepted)
        self.assertIsNotNone(current_with_inline.world)
        assert current_with_inline.world is not None

        binding = current_with_inline.world.resolved.resolve_exact(
            ExactCall("Dog", "describe", (), None)
        )
        self.assertIsNotNone(binding)
        assert binding is not None

        inline = InlineDependency(
            cert_id="inline-dog",
            exact_call=ExactCall("Dog", "describe", (), None),
            binding_id=binding.binding_id,
            body_id=binding.body_id,
            body_digest=binding.body_digest,
            inline_digest="inline-v1",
        )
        inline_v2_metadata = (
            replace(
                inline_v1_metadata[0],
                inline_digest="inline-v2",
            ),
        )

        result = validate_candidate(
            base.semantic,
            inline_v2_metadata,
            calls + (inline,),
            current=current_with_inline.world,
        )
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.DIRECT_INLINE_BODY_CHANGED.value,
            result.decision.reasons,
        )

    def test_final_family_rejects_new_specialization_even_when_covariant(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        final = FinalDependency.emit(
            current.semantic,
            cert_id="final-describe",
            receiver_bound="Animal",
            selector="describe",
        )
        dependencies = (
            scenario.initial_configuration.root.all_dependencies()
            + (final,)
        )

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
        self.assertEqual(full.decision, incremental.decision)
        self.assertEqual(full.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.FINALITY_INVALIDATED.value,
            full.decision.reasons,
        )

    def test_final_family_ignores_unrelated_selector(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        final = FinalDependency.emit(
            current.semantic,
            cert_id="final-describe",
            receiver_bound="Animal",
            selector="describe",
        )

        unrelated = DispatchWorld(
            graph=current.semantic.graph,
            entries=current.semantic.entries
            + (RouteEntry(RouteKey("Socket", "unrelated"), ()),),
            generic_descriptors=current.semantic.generic_descriptors,
            world_id="W-unrelated-final",
        )

        full = validate_candidate(
            unrelated,
            (),
            (final,),
            current=current,
        )
        incremental = validate_candidate_incremental(
            current,
            unrelated,
            (),
            (final,),
        )
        self.assertEqual(full.decision, incremental.decision)
        self.assertTrue(full.decision.accepted)


if __name__ == "__main__":
    unittest.main()
