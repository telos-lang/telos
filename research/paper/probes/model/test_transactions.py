import unittest
from dataclasses import replace

from .core import Arm, BindingCert, CallCert, CodeImage, MachineState, RouteKey
from .core import SelectorAbsentCert, register_code, publish
from .fixtures import base_world, route_with


class TransactionTests(unittest.TestCase):
    def test_failed_publication_is_atomic_and_old_state_remains_usable(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        loaded = register_code(MachineState(0, world), CodeImage("client", (cert,)))
        self.assertTrue(loaded.accepted)
        state = loaded.state
        entry = state.current.entry("Dog", "format")
        unsafe = Arm("dog-socket", ("Dog",), "Socket", "s", "s")
        candidate = route_with(state.current, "Dog", "format", entry.arms + (unsafe,))
        rejected = publish(state, candidate)
        self.assertFalse(rejected.accepted)
        self.assertIs(rejected.state, state)
        self.assertEqual(rejected.state.current, state.current)
        unchanged = publish(state, state.current)
        self.assertTrue(unchanged.accepted)
        self.assertEqual(unchanged.state.epoch, state.epoch + 1)
        self.assertIs(unchanged.state.current, state.current)
        self.assertEqual(unchanged.state.loaded_code, state.loaded_code)

    def test_newly_registered_code_dependencies_join_the_live_union(self):
        world = base_world()
        state = MachineState(0, world)
        old_call = CallCert("Animal", "format", ("Animal",), "Text")
        first = register_code(state, CodeImage("old", (old_call,)))
        self.assertTrue(first.accepted)
        absent = SelectorAbsentCert(RouteKey("Dog", "newSelector"), "negative-site")
        second = register_code(first.state, CodeImage("new", (absent,)))
        self.assertTrue(second.accepted)
        inserted = route_with(second.state.current, "Dog", "newSelector", ())
        rejected = publish(second.state, inserted)
        self.assertFalse(rejected.accepted)
        self.assertIn("ABSENCE_INVALIDATED", rejected.reasons)
        self.assertIs(rejected.state, second.state)

    def test_direct_body_dependency_blocks_publication_atomically(self):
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
            MachineState(7, world),
            CodeImage("direct-client", (direct,)),
        )
        self.assertTrue(loaded.accepted)
        state = loaded.state
        changed = replace(base, body_digest="body-v2")
        candidate = route_with(
            state.current,
            "Animal",
            "format",
            (changed,),
        )
        rejected = publish(state, candidate)
        self.assertFalse(rejected.accepted)
        self.assertIn("DIRECT_BODY_CHANGED", rejected.reasons)
        self.assertIs(rejected.state, state)
        self.assertEqual(rejected.state.epoch, state.epoch)
        self.assertIs(rejected.state.current, state.current)
        self.assertEqual(rejected.state.loaded_code, state.loaded_code)

    def test_duplicate_code_registration_is_rejected_without_state_change(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        first = register_code(
            MachineState(2, world),
            CodeImage("client", (cert,)),
        )
        self.assertTrue(first.accepted)
        duplicate = register_code(
            first.state,
            CodeImage("client", ()),
        )
        self.assertFalse(duplicate.accepted)
        self.assertIn("DUPLICATE_CODE_ID", duplicate.reasons)
        self.assertIs(duplicate.state, first.state)
        self.assertEqual(duplicate.state.epoch, first.state.epoch)
        self.assertEqual(duplicate.state.loaded_code, first.state.loaded_code)

    def test_code_registration_checks_certificate_before_atomic_install(self):
        world = base_world()
        missing = CallCert("Animal", "absent", ("Animal",), "Text")
        state = MachineState(4, world)
        result = register_code(state, CodeImage("bad-image", (missing,)))
        self.assertFalse(result.accepted)
        self.assertIs(result.state, state)
        self.assertEqual(result.state.loaded_code, ())
        self.assertEqual(result.state.epoch, 4)
        self.assertIs(result.state.current, world)


if __name__ == "__main__":
    unittest.main()
