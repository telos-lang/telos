import unittest

from .core import Arm, CallCert, CodeImage, MachineState, RouteEntry, RouteKey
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
        self.assertTrue(publish(state, state.current).accepted)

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

    def test_code_registration_checks_certificate_before_atomic_install(self):
        world = base_world()
        missing = CallCert("Animal", "absent", ("Animal",), "Text")
        state = MachineState(4, world)
        result = register_code(state, CodeImage("bad-image", (missing,)))
        self.assertFalse(result.accepted)
        self.assertIs(result.state, state)
        self.assertEqual(result.state.loaded_code, ())


if __name__ == "__main__":
    unittest.main()
