import json
import unittest

from . import gen_route_fixture as gen
from . import regions as rg


class RouteFixtureTests(unittest.TestCase):
    def test_committed_fixture_matches_generator(self):
        self.assertTrue(gen.FIXTURE_PATH.exists(), "run python3 -m model.gen_route_fixture")
        self.assertEqual(
            gen.FIXTURE_PATH.read_text(),
            gen.render(),
            "fixture is stale: run python3 -m model.gen_route_fixture",
        )

    def test_fixture_covers_every_oracle_verdict(self):
        cases = json.loads(gen.render())["cases"]
        reasons = {case["oracle_reason"] for case in cases}
        self.assertEqual(reasons, {"", "ambiguous", "duplicate", "widening"})
        self.assertTrue(any(call["covered"] for case in cases for call in case["calls"]))
        self.assertTrue(any(not call["covered"] for case in cases for call in case["calls"]))

    def test_tag_encoding_matches_inheritance(self):
        universe = gen.universe_for(gen.HIERARCHIES["tree"])
        self.assertEqual(universe.den(rg.atom("A")), frozenset({"A", "B", "C"}))
        self.assertEqual(universe.den(rg.atom(gen.ROOT)), frozenset(universe.tags))
        self.assertEqual(universe.den(gen.region_of(("B", "D"))), frozenset({"B", "D"}))


if __name__ == "__main__":
    unittest.main()
