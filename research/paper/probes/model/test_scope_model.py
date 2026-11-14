"""Authored fixed-universe scope controls. Intentionally not executed here."""

import unittest
from dataclasses import replace

from .checker import validate_candidate
from .core import DispatchWorld, TypeGraph
from .decisions import DecisionKind, ReasonCode
from .projection import BindingMetadata
from .scenarios import build_paper_scenario
from .scope import compare_scope, enforce_fixed_scope, scope_diagnostics


class ScopeModelTests(unittest.TestCase):
    def test_new_runtime_subtype_is_rejected_as_outside_fixed_universe(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        graph = current.semantic.graph
        grown = TypeGraph(
            types=graph.types + ("Fox",),
            parents=graph.parents + (("Fox", ("Animal",)),),
            runtime_types=graph.runtime_types + ("Fox",),
        )
        candidate = DispatchWorld(
            graph=grown,
            entries=current.semantic.entries,
            generic_descriptors=current.semantic.generic_descriptors,
            world_id="W-fox",
        )

        diff = compare_scope(current.semantic, candidate)
        self.assertEqual(diff.added_types, ("Fox",))
        self.assertEqual(diff.added_runtime_types, ("Fox",))
        self.assertIn("added-types:Fox", scope_diagnostics(diff))

        result = validate_candidate(
            candidate,
            (),
            (),
            current=current,
        )
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.TYPE_UNIVERSE_CHANGED.value,
            result.decision.reasons,
        )

    def test_hierarchy_rewire_is_rejected_even_without_new_type(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        graph = current.semantic.graph
        rewired_parents = tuple(
            ("Dog", ("Object",))
            if child == "Dog"
            else (child, parents)
            for child, parents in graph.parents
        )
        rewired = TypeGraph(
            types=graph.types,
            parents=rewired_parents,
            runtime_types=graph.runtime_types,
        )
        candidate = DispatchWorld(
            graph=rewired,
            entries=current.semantic.entries,
            generic_descriptors=current.semantic.generic_descriptors,
            world_id="W-rewired",
        )

        diff = compare_scope(current.semantic, candidate)
        self.assertEqual(len(diff.parent_changes), 1)
        self.assertEqual(diff.parent_changes[0].type_id, "Dog")
        self.assertFalse(enforce_fixed_scope(current.semantic, candidate).accepted)

    def test_runtime_exact_type_set_change_is_rejected(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        graph = current.semantic.graph
        changed = TypeGraph(
            types=graph.types,
            parents=graph.parents,
            runtime_types=graph.runtime_types + ("Object",),
        )
        candidate = DispatchWorld(
            graph=changed,
            entries=current.semantic.entries,
            generic_descriptors=current.semantic.generic_descriptors,
            world_id="W-runtime-growth",
        )

        diff = compare_scope(current.semantic, candidate)
        self.assertEqual(diff.added_runtime_types, ("Object",))
        decision = enforce_fixed_scope(current.semantic, candidate)
        self.assertEqual(decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.TYPE_UNIVERSE_CHANGED.value,
            decision.reasons,
        )

    def test_generic_descriptor_growth_is_rejected_separately(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        candidate = replace(
            current.semantic,
            generic_descriptors=(
                current.semantic.generic_descriptors + ("G.new",)
            ),
            world_id="W-generic-growth",
        )

        diff = compare_scope(current.semantic, candidate)
        self.assertEqual(diff.added_generics, ("G.new",))
        decision = enforce_fixed_scope(current.semantic, candidate)
        self.assertEqual(decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.GENERIC_UNIVERSE_CHANGED.value,
            decision.reasons,
        )

    def test_call_contract_does_not_guarantee_value_behavior_identity(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current
        calls = scenario.initial_configuration.root.all_dependencies()

        old_row = current.resolved.rows[0]
        metadata = (
            BindingMetadata(
                binding_id=old_row.binding.binding_id,
                body_id=old_row.binding.body_id,
                body_digest="different-behavior-same-type",
                inline_digest=old_row.binding.inline_digest,
            ),
        )
        result = validate_candidate(
            current.semantic,
            metadata,
            calls,
            current=current,
        )
        self.assertTrue(result.decision.accepted)

    def test_unchanged_scope_is_accepted(self):
        scenario = build_paper_scenario()
        current = scenario.initial_configuration.root.current.semantic
        diff = compare_scope(current, current)
        self.assertFalse(diff.changed)
        self.assertEqual(scope_diagnostics(diff), ())
        self.assertTrue(enforce_fixed_scope(current, current).accepted)


if __name__ == "__main__":
    unittest.main()
