import unittest

from .core import Arm, DispatchKey, DispatchWorld, Guard, RouteEntry, RouteKey, SelectionKind, Tri
from .core import select_minima, select_reference
from .enumerate import enumerate_worlds
from .fixtures import demo_graph


class SelectorTests(unittest.TestCase):
    def test_more_specific_arm_wins_independent_of_declaration_order(self):
        graph = demo_graph()
        broad = Arm("broad", ("Animal",), "Text", "bb", "h1")
        narrow = Arm("narrow", ("Dog",), "HtmlText", "nb", "h2")
        for arms in ((broad, narrow), (narrow, broad)):
            world = DispatchWorld(graph, (RouteEntry(RouteKey("Dog", "f"), arms),))
            key = DispatchKey("Dog", "f", ("Dog",))
            self.assertEqual(select_minima(world, key).arm, narrow)
            self.assertEqual(select_reference(world, key).arm, narrow)

    def test_incomparable_minima_are_ambiguous_until_a_meet_arm_exists(self):
        graph = demo_graph()
        left = Arm("left", ("Left", "Object"), "Text", "l", "l")
        right = Arm("right", ("Object", "Right"), "Text", "r", "r")
        key = DispatchKey("Animal", "combine", ("Meet", "Meet"))
        incoherent = DispatchWorld(
            graph, (RouteEntry(RouteKey("Animal", "combine"), (left, right)),)
        )
        self.assertEqual(select_reference(incoherent, key).kind, SelectionKind.AMBIGUOUS)
        self.assertEqual(select_minima(incoherent, key).kind, SelectionKind.AMBIGUOUS)
        meet = Arm("meet", ("Meet", "Meet"), "HtmlText", "m", "m")
        coherent = DispatchWorld(
            graph, (RouteEntry(RouteKey("Animal", "combine"), (left, right, meet)),)
        )
        ref = select_reference(coherent, key)
        self.assertEqual(ref.kind, SelectionKind.SELECTED)
        self.assertEqual(ref.arm, meet)
        self.assertTrue(
            all(graph.vector_leq(meet.parameters, arm.parameters) for arm in (left, right))
        )
        self.assertTrue(coherent.well_formed())

    def test_unknown_guard_fails_closed_even_when_another_arm_matches(self):
        graph = demo_graph()
        known = Arm("known", ("Dog",), "HtmlText", "k", "k")
        uncertain = Arm("uncertain", ("Animal",), "Text", "u", "u", Guard(()))
        world = DispatchWorld(
            graph, (RouteEntry(RouteKey("Dog", "f"), (known, uncertain)),)
        )
        key = DispatchKey("Dog", "f", ("Dog",))
        self.assertEqual(select_reference(world, key).kind, SelectionKind.UNKNOWN)
        self.assertEqual(select_minima(world, key).kind, SelectionKind.UNKNOWN)
        self.assertFalse(world.well_formed())

    def test_duplicate_equivalent_parameter_domains_are_rejected(self):
        graph = demo_graph()
        arms = (
            Arm("first", ("Animal",), "Text", "b1", "h1"),
            Arm("second", ("Animal",), "HtmlText", "b2", "h2"),
        )
        world = DispatchWorld(graph, (RouteEntry(RouteKey("Animal", "f"), arms),))
        self.assertFalse(world.well_formed())
        key = DispatchKey("Animal", "f", ("Dog",))
        self.assertEqual(select_reference(world, key).kind, SelectionKind.AMBIGUOUS)

    def test_bounded_world_enumerator_compares_independent_definitions(self):
        result = enumerate_worlds(max_arms=3)
        self.assertEqual(result["worlds_checked"], 130)
        self.assertEqual(result["oracle_algorithm_disagreements"], 0)


if __name__ == "__main__":
    unittest.main()
