"""Authored world-aware cache controls. Intentionally not executed here."""

import unittest
from dataclasses import replace

from .cache import (
    CacheKey,
    ResolutionCache,
    UnversionedResolutionCache,
    cache_matches_cold,
)
from .core import SelectionKind
from .scenarios import build_paper_scenario
from .semantic import ExactCall


class CacheModelTests(unittest.TestCase):
    def test_world_aware_cache_tracks_behavior_change_across_publication(self):
        scenario = build_paper_scenario()
        old_world = scenario.initial_configuration.root.current.semantic
        new_world = scenario.safe_candidate
        call = ExactCall("Dog", "describe", (), None)

        cache = ResolutionCache()
        old = cache.resolve(old_world, call)
        new = cache.resolve(new_world, call)

        self.assertEqual(old.kind, SelectionKind.SELECTED)
        self.assertEqual(new.kind, SelectionKind.SELECTED)
        self.assertIsNotNone(old.arm)
        self.assertIsNotNone(new.arm)
        assert old.arm is not None and new.arm is not None
        self.assertEqual(old.arm.arm_id, "describe-old-arm")
        self.assertEqual(new.arm.arm_id, "describe-dog-arm")
        self.assertEqual(cache.stats().misses, 2)
        self.assertEqual(cache.stats().entries, 2)

    def test_repeated_lookup_in_same_world_is_a_cache_hit(self):
        scenario = build_paper_scenario()
        world = scenario.initial_configuration.root.current.semantic
        call = ExactCall("Dog", "describe", (), None)

        cache = ResolutionCache()
        first = cache.resolve(world, call)
        second = cache.resolve(world, call)
        self.assertEqual(first, second)
        self.assertEqual(cache.stats().hits, 1)
        self.assertEqual(cache.stats().misses, 1)
        self.assertEqual(cache.stats().entries, 1)

    def test_unversioned_cache_returns_stale_old_world_selection(self):
        scenario = build_paper_scenario()
        old_world = scenario.initial_configuration.root.current.semantic
        new_world = scenario.safe_candidate
        call = ExactCall("Dog", "describe", (), None)

        mutant = UnversionedResolutionCache()
        old = mutant.resolve(old_world, call)
        stale = mutant.resolve(new_world, call)

        self.assertEqual(stale, old)
        self.assertIsNotNone(stale.arm)
        assert stale.arm is not None
        self.assertEqual(stale.arm.arm_id, "describe-old-arm")

    def test_cache_key_distinguishes_exact_generic_descriptor(self):
        plain = CacheKey(
            "W",
            ExactCall("Dog", "describe", (), None),
        )
        generic = CacheKey(
            "W",
            ExactCall("Dog", "describe", (), "G.text"),
        )
        self.assertNotEqual(plain, generic)

    def test_world_identity_reuse_for_different_semantics_is_rejected(self):
        scenario = build_paper_scenario()
        old_world = scenario.initial_configuration.root.current.semantic
        reused = replace(scenario.safe_candidate, world_id=old_world.world_id)
        call = ExactCall("Dog", "describe", (), None)

        cache = ResolutionCache()
        cache.resolve(old_world, call)
        with self.assertRaises(ValueError):
            cache.resolve(reused, call)

    def test_cache_agrees_with_cold_selection_for_retained_call_domain(self):
        scenario = build_paper_scenario()
        cert = scenario.old_caller.dependencies[0]
        cache = ResolutionCache()
        self.assertTrue(
            cache_matches_cold(
                cache,
                scenario.safe_candidate,
                cert.exact_domain,
            )
        )


if __name__ == "__main__":
    unittest.main()
