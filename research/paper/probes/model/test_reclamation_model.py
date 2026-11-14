"""Authored capture/reclamation race controls. Intentionally not executed here."""

import unittest

from .reclamation import (
    explore_capture_reclaim_race,
    initial_lifetime_state,
    pin_hazard,
    protect_current,
    publish_world,
    reclaim_retired,
    release_lease,
)


class ReclamationModelTests(unittest.TestCase):
    def test_hazard_protocol_has_no_use_after_reclaim_in_bounded_interleavings(self):
        outcomes = explore_capture_reclaim_race()
        self.assertEqual(len(outcomes), 6)
        self.assertTrue(all(outcome.violation is None for outcome in outcomes))

    def test_broken_reclaimer_exposes_protect_publish_reclaim_pin_counterexample(self):
        outcomes = explore_capture_reclaim_race(ignore_hazards=True)
        counterexamples = [
            outcome
            for outcome in outcomes
            if outcome.violation is not None
        ]
        self.assertGreaterEqual(len(counterexamples), 1)
        self.assertIn(
            ("protect", "publish", "reclaim", "pin"),
            tuple(outcome.schedule for outcome in counterexamples),
        )
        matching = next(
            outcome
            for outcome in counterexamples
            if outcome.schedule
            == ("protect", "publish", "reclaim", "pin")
        )
        self.assertIn("USE_AFTER_RECLAIM", matching.violation)

    def test_live_lease_blocks_reclamation_until_release(self):
        state = initial_lifetime_state()
        state = protect_current(state, "reader")
        state = pin_hazard(state, "reader")
        state = publish_world(state, "W1")
        state = reclaim_retired(state)

        old = next(world for world in state.worlds if world.world_id == "W0")
        self.assertFalse(old.reclaimed)
        self.assertEqual(old.leases, 1)

        state = release_lease(state, "reader")
        state = reclaim_retired(state)
        old = next(world for world in state.worlds if world.world_id == "W0")
        self.assertTrue(old.reclaimed)
        self.assertEqual(old.leases, 0)

    def test_unprotected_retired_world_can_be_reclaimed(self):
        state = initial_lifetime_state()
        state = publish_world(state, "W1")
        state = reclaim_retired(state)
        old = next(world for world in state.worlds if world.world_id == "W0")
        self.assertTrue(old.reclaimed)


if __name__ == "__main__":
    unittest.main()
