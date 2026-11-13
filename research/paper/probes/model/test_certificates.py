import unittest
from dataclasses import replace

from .core import Arm, BindingCert, CallCert, DispatchKey, DispatchWorld, FunctionType
from .core import Guard, RouteEntry, RouteKey, SelectionKind, Tri, callable_subtype
from .core import check_call, check_dependency, check_world, select_minima
from .fixtures import base_world, demo_graph, route_with


class CertificateTests(unittest.TestCase):
    def test_covariant_specialization_satisfies_retained_call(self):
        world = base_world()
        entry = world.entry("Dog", "format")
        specialized = Arm("dog", ("Dog",), "HtmlText", "dog-bind", "dog-body")
        candidate = route_with(world, "Dog", "format", entry.arms + (specialized,))
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        self.assertTrue(candidate.well_formed())
        self.assertTrue(check_call(candidate, cert).ok)
        selection = select_minima(
            candidate, DispatchKey("Dog", "format", ("Dog",))
        )
        self.assertEqual(selection.arm, specialized)

    def test_result_widening_and_lost_coverage_are_rejected(self):
        world = base_world()
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        dog_entry = world.entry("Dog", "format")
        unsafe = Arm("dog-socket", ("Dog",), "Socket", "s", "s")
        widened = route_with(world, "Dog", "format", dog_entry.arms + (unsafe,))
        self.assertIn("RESULT_WIDENING", check_call(widened, cert).reasons)
        uncovered = DispatchWorld(
            world.graph,
            tuple(e for e in world.entries if e.key != RouteKey("Dog", "format")),
            world.generic_descriptors,
            "missing-dog",
        )
        self.assertIn("UNCOVERED_TUPLE", check_call(uncovered, cert).reasons)

    def test_empty_static_domain_is_vacuously_covered(self):
        world = base_world()
        cert = CallCert("Never", "missing", ("Never",), "Text")
        self.assertEqual(cert.domain(world.graph), ())
        self.assertTrue(check_call(world, cert).ok)

    def test_parameter_contravariance_and_result_covariance(self):
        graph = demo_graph()
        expected = FunctionType(("Animal",), "Text")
        accepts_broader = FunctionType(("Object",), "HtmlText")
        accepts_equal_parameter = FunctionType(("Animal",), "HtmlText")
        rejects_narrower = FunctionType(("Dog",), "HtmlText")
        self.assertTrue(callable_subtype(graph, accepts_broader, expected))
        self.assertTrue(callable_subtype(graph, accepts_equal_parameter, expected))
        self.assertFalse(callable_subtype(graph, rejects_narrower, expected))
        self.assertFalse(
            callable_subtype(
                graph,
                FunctionType(("Object",), "Socket"),
                expected,
            )
        )

    def test_world_rejects_unique_more_specific_result_widening(self):
        graph = demo_graph()
        broad = Arm("broad", ("Animal",), "Text", "broad-bind", "broad-body")
        narrow = Arm("narrow", ("Dog",), "Socket", "narrow-bind", "narrow-body")
        world = DispatchWorld(
            graph,
            (RouteEntry(RouteKey("Dog", "format"), (broad, narrow)),),
        )
        selection = select_minima(world, DispatchKey("Dog", "format", ("Dog",)))
        self.assertEqual(selection.kind, SelectionKind.SELECTED)
        self.assertEqual(selection.arm, narrow)
        self.assertFalse(world.well_formed())
        self.assertIn("WORLD_INVALID", check_world(world).reasons)

    def test_receiver_entries_are_exact_and_not_merged(self):
        world = base_world()
        dog_arm = Arm("dog-only", ("Animal",), "HtmlText", "d", "d")
        candidate = route_with(world, "Dog", "format", (dog_arm,))
        dog = select_minima(candidate, DispatchKey("Dog", "format", ("Dog",)))
        animal = select_minima(candidate, DispatchKey("Animal", "format", ("Dog",)))
        self.assertEqual(dog.arm, dog_arm)
        self.assertEqual(animal.arm.arm_id, "base-Animal")

    def test_exact_generic_descriptor_and_unknown_guard(self):
        world = base_world()
        route = RouteKey("Animal", "generic")
        keys = (
            DispatchKey("Animal", "generic", ("Animal",), None),
            DispatchKey("Animal", "generic", ("Animal",), "G.text"),
            DispatchKey("Animal", "generic", ("Animal",), "G.html"),
        )
        guard = Guard(((keys[0], Tri.FALSE), (keys[1], Tri.TRUE), (keys[2], Tri.FALSE)))
        arm = Arm("generic", ("Animal",), "Text", "g", "g", guard)
        candidate = route_with(world, "Animal", "generic", (arm,))
        self.assertEqual(select_minima(candidate, keys[1]).kind, SelectionKind.SELECTED)
        self.assertEqual(select_minima(candidate, keys[2]).kind, SelectionKind.MISS)
        self.assertEqual(
            select_minima(candidate, DispatchKey("Animal", "generic", ("Dog",), "G.unknown")).kind,
            SelectionKind.UNKNOWN,
        )
        self.assertIn("UNKNOWN_GENERIC", check_call(candidate, CallCert("Animal", "generic", ("Animal",), "Text", "G.unknown")).reasons)

    def test_unknown_guard_in_a_certified_domain_rejects(self):
        world = base_world()
        base = world.entry("Animal", "format")
        uncertain = replace(base.arms[0], guard=Guard(()))
        candidate = route_with(world, "Animal", "format", (uncertain,))
        cert = CallCert("Animal", "format", ("Animal",), "Text")
        self.assertIn("UNKNOWN_CONDITION", check_call(candidate, cert).reasons)

    def test_direct_body_identity_is_stricter_than_call_contract(self):
        world = base_world()
        base = world.entry("Animal", "format").arms[0]
        call = CallCert("Animal", "format", ("Animal",), "Text")
        direct = BindingCert(RouteKey("Animal", "format"), base.arm_id, base.binding_id, base.body_digest)
        changed = replace(base, body_digest="body-v2")
        candidate = route_with(world, "Animal", "format", (changed,))
        self.assertTrue(check_call(candidate, call).ok)
        result = check_dependency(candidate, direct)
        self.assertFalse(result.ok)
        self.assertIn("DIRECT_BODY_CHANGED", result.reasons)

    def test_missing_exact_binding_identity_makes_candidate_invalid(self):
        world = base_world()
        entry = world.entry("Dog", "format")
        malformed = replace(entry.arms[0], binding_id="")
        candidate = route_with(world, "Dog", "format", (malformed,))
        result = check_world(candidate)
        self.assertFalse(result.ok)
        self.assertIn("WORLD_INVALID", result.reasons)


if __name__ == "__main__":
    unittest.main()
