import unittest
from dataclasses import replace

from .core import Arm, BindingCert, CodeImage, MachineState, RouteKey, SelectorAbsentCert
from .core import CallCert, DependencyIndex, register_code, publish, publish_incremental
from .fixtures import base_world, route_with


class IncrementalTests(unittest.TestCase):
    def assert_publication_equivalent(self, state, candidate):
        full = publish(state, candidate)
        incremental = publish_incremental(state, candidate)
        self.assertEqual(full.accepted, incremental.accepted)
        self.assertEqual(full.reasons, incremental.reasons)
        if full.accepted:
            self.assertEqual(full.state.epoch, incremental.state.epoch)
            self.assertEqual(full.state.current, incremental.state.current)
            self.assertEqual(full.state.loaded_code, incremental.state.loaded_code)
        else:
            self.assertIs(full.state, state)
            self.assertIs(incremental.state, state)
        return full, incremental

    def test_incremental_and_full_validation_agree_on_covariant_change(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        loaded = register_code(MachineState(0, world), CodeImage("client", (cert,)))
        dog_entry = world.entry("Dog", "format")
        safe = Arm("dog", ("Dog",), "HtmlText", "db", "dh")
        candidate = route_with(world, "Dog", "format", dog_entry.arms + (safe,))
        full, incremental = self.assert_publication_equivalent(loaded.state, candidate)
        self.assertTrue(full.accepted)

    def test_global_route_incoherence_is_checked_outside_dependency_footprints(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        loaded = register_code(MachineState(0, world), CodeImage("client", (cert,)))
        left = Arm("left", ("Left", "Object"), "Text", "l", "l")
        right = Arm("right", ("Object", "Right"), "Text", "r", "r")
        candidate = route_with(world, "Animal", "debugOnly", (left, right))
        full, incremental = self.assert_publication_equivalent(loaded.state, candidate)
        self.assertFalse(full.accepted)
        self.assertIn("WORLD_INVALID", incremental.reasons)

    def test_negative_insertion_is_indexed_and_rejected_incrementally(self):
        world = base_world()
        route = RouteKey("Dog", "introducedLater")
        absent = SelectorAbsentCert(route, "absent-lookup")
        loaded = register_code(MachineState(0, world), CodeImage("client", (absent,)))
        index = DependencyIndex.build(world.graph, loaded.state.loaded_code)
        self.assertIn("client", index.affected_code(frozenset((route,))))
        candidate = route_with(world, "Dog", "introducedLater", ())
        full, incremental = self.assert_publication_equivalent(loaded.state, candidate)
        self.assertFalse(full.accepted)
        self.assertIn("ABSENCE_INVALIDATED", incremental.reasons)

    def test_unrelated_selector_edit_does_not_skip_any_changed_dependency(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        loaded = register_code(MachineState(0, world), CodeImage("client", (cert,)))
        candidate = route_with(world, "Animal", "debugOnly", ())
        changed = world.changed_route_keys(candidate)
        self.assertNotIn(RouteKey("Animal", "debugOnly"), cert.footprint(world.graph))
        full, incremental = self.assert_publication_equivalent(loaded.state, candidate)
        self.assertTrue(full.accepted)

    def test_changed_route_body_edit_matches_full_and_incremental_verdicts(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        loaded = register_code(MachineState(0, world), CodeImage("client", (cert,)))
        entry = world.entry("Dog", "format")
        changed_arm = replace(entry.arms[0], body_digest="new-body")
        candidate = route_with(world, "Dog", "format", (changed_arm,))
        full, incremental = self.assert_publication_equivalent(loaded.state, candidate)
        self.assertTrue(full.accepted)

    def test_direct_binding_body_edit_is_rechecked_incrementally(self):
        world = base_world()
        base = world.entry("Animal", "format").arms[0]
        direct = BindingCert(
            RouteKey("Animal", "format"),
            base.arm_id,
            base.binding_id,
            base.body_digest,
            "direct-site",
        )
        loaded = register_code(
            MachineState(0, world),
            CodeImage("direct-client", (direct,)),
        )
        self.assertTrue(loaded.accepted)
        changed = replace(base, body_digest="body-v2")
        candidate = route_with(world, "Animal", "format", (changed,))
        index = DependencyIndex.build(world.graph, loaded.state.loaded_code)
        changed_keys = world.changed_route_keys(candidate)
        self.assertIn("direct-client", index.affected_code(changed_keys))
        full, incremental = self.assert_publication_equivalent(loaded.state, candidate)
        self.assertFalse(full.accepted)
        self.assertIn("DIRECT_BODY_CHANGED", incremental.reasons)

    def test_result_monotonicity_violation_rejects_before_dependency_locality(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        loaded = register_code(
            MachineState(0, world),
            CodeImage("client", (cert,)),
        )
        self.assertTrue(loaded.accepted)
        entry = world.entry("Dog", "format")
        widening = Arm("dog-socket", ("Dog",), "Socket", "socket-bind", "socket-body")
        candidate = route_with(
            world,
            "Dog",
            "format",
            entry.arms + (widening,),
        )
        full, incremental = self.assert_publication_equivalent(loaded.state, candidate)
        self.assertFalse(full.accepted)
        self.assertEqual(full.reasons, ("WORLD_INVALID",))

    def test_type_and_generic_universe_changes_match_full_validation(self):
        world = base_world()
        state = MachineState(0, world)

        from .core import DispatchWorld, TypeGraph

        extended_graph = TypeGraph(
            world.graph.types + ("NewType",),
            world.graph.parents + (("NewType", ("Object",)),),
            world.graph.runtime_types + ("NewType",),
        )
        type_changed = DispatchWorld(
            extended_graph,
            world.entries,
            world.generic_descriptors,
            "type-changed",
        )
        full, incremental = self.assert_publication_equivalent(state, type_changed)
        self.assertFalse(full.accepted)
        self.assertEqual(full.reasons, ("TYPE_UNIVERSE_CHANGED",))

        generic_changed = DispatchWorld(
            world.graph,
            world.entries,
            world.generic_descriptors + ("G.new",),
            "generic-changed",
        )
        full, incremental = self.assert_publication_equivalent(state, generic_changed)
        self.assertFalse(full.accepted)
        self.assertEqual(full.reasons, ("GENERIC_UNIVERSE_CHANGED",))


if __name__ == "__main__":
    unittest.main()
