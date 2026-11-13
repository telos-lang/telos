import unittest

from .core import Arm, CodeImage, MachineState, RouteEntry, RouteKey, SelectorAbsentCert
from .core import CallCert, DependencyIndex, register_code, publish, publish_incremental
from .fixtures import base_world, route_with


class IncrementalTests(unittest.TestCase):
    def test_incremental_and_full_validation_agree_on_covariant_change(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        loaded = register_code(MachineState(0, world), CodeImage("client", (cert,)))
        dog_entry = world.entry("Dog", "format")
        safe = Arm("dog", ("Dog",), "HtmlText", "db", "dh")
        candidate = route_with(world, "Dog", "format", dog_entry.arms + (safe,))
        full = publish(loaded.state, candidate)
        incremental = publish_incremental(loaded.state, candidate)
        self.assertEqual(full.accepted, incremental.accepted)
        self.assertEqual(full.reasons, incremental.reasons)

    def test_global_route_incoherence_is_checked_outside_dependency_footprints(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        loaded = register_code(MachineState(0, world), CodeImage("client", (cert,)))
        left = Arm("left", ("Left", "Object"), "Text", "l", "l")
        right = Arm("right", ("Object", "Right"), "Text", "r", "r")
        candidate = route_with(world, "Animal", "debugOnly", (left, right))
        full = publish(loaded.state, candidate)
        incremental = publish_incremental(loaded.state, candidate)
        self.assertFalse(full.accepted)
        self.assertFalse(incremental.accepted)
        self.assertIn("WORLD_INVALID", incremental.reasons)

    def test_negative_insertion_is_indexed_and_rejected_incrementally(self):
        world = base_world()
        route = RouteKey("Dog", "introducedLater")
        absent = SelectorAbsentCert(route, "absent-lookup")
        loaded = register_code(MachineState(0, world), CodeImage("client", (absent,)))
        index = DependencyIndex.build(world.graph, loaded.state.loaded_code)
        self.assertIn("client", index.affected_code(frozenset((route,))))
        candidate = route_with(world, "Dog", "introducedLater", ())
        full = publish(loaded.state, candidate)
        incremental = publish_incremental(loaded.state, candidate)
        self.assertFalse(full.accepted)
        self.assertFalse(incremental.accepted)
        self.assertIn("ABSENCE_INVALIDATED", incremental.reasons)
        self.assertIs(incremental.state, loaded.state)

    def test_unrelated_selector_edit_does_not_skip_any_changed_dependency(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        loaded = register_code(MachineState(0, world), CodeImage("client", (cert,)))
        candidate = route_with(world, "Animal", "debugOnly", ())
        changed = world.changed_route_keys(candidate)
        self.assertNotIn(RouteKey("Animal", "debugOnly"), cert.footprint(world.graph))
        full = publish(loaded.state, candidate)
        incremental = publish_incremental(loaded.state, candidate)
        self.assertEqual(full.accepted, incremental.accepted)
        self.assertEqual(full.reasons, incremental.reasons)

    def test_changed_route_body_edit_matches_full_and_incremental_verdicts(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        loaded = register_code(MachineState(0, world), CodeImage("client", (cert,)))
        entry = world.entry("Dog", "format")
        from dataclasses import replace

        changed_arm = replace(entry.arms[0], body_digest="new-body")
        candidate = route_with(world, "Dog", "format", (changed_arm,))
        full = publish(loaded.state, candidate)
        incremental = publish_incremental(loaded.state, candidate)
        self.assertEqual(full.accepted, incremental.accepted)
        self.assertEqual(full.reasons, incremental.reasons)


if __name__ == "__main__":
    unittest.main()
