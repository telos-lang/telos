"""Authored ownership and reclamation controls. Intentionally not executed here."""

import unittest

from .handles import (
    ExactMethodHandle,
    acquire_frozen_family,
)
from .projection import ResolvedBinding
from .retention import (
    add_owner,
    collect_unreachable,
    drop_owner,
    owner_for_exact_handle,
    owner_for_frozen_family,
    publish_retained,
    retention_from_configuration,
)
from .scenarios import build_paper_scenario
from .semantic import ExactCall


def _report_handle(scenario):
    return ExactMethodHandle(
        handle_id="report-exact",
        acquired_world_id="W0",
        exact_call=ExactCall("Animal", "report", (), None),
        binding=ResolvedBinding(
            arm_id="report-arm",
            binding_id="report-binding",
            body_id=scenario.old_caller.body_id,
            body_digest=scenario.old_caller.body_digest,
            inline_digest=None,
            receiver_bound="Animal",
            argument_bounds=(),
            result="Text",
        ),
        body=scenario.old_caller,
        result_bound="Text",
    )


class RetentionModelTests(unittest.TestCase):
    def test_loaded_code_registry_becomes_initial_retention_owners(self):
        scenario = build_paper_scenario()
        state = retention_from_configuration(scenario.initial_configuration)
        owners = {owner.owner_id for owner in state.owners}
        self.assertIn("code:describe-old-code", owners)
        self.assertIn("code:report-code", owners)
        self.assertEqual(
            set(state.current.resolved.world_id for _ in (0,)),
            {"W0"},
        )

    def test_exact_handle_keeps_old_call_obligations_after_public_owner_unloads(self):
        scenario = build_paper_scenario()
        state = retention_from_configuration(scenario.initial_configuration)

        # Simulate unloading the public caller while an escaped exact handle
        # still reaches that old executable body.
        state = drop_owner(state, "code:report-code")
        handle = _report_handle(scenario)
        state = add_owner(state, owner_for_exact_handle(handle))

        rejected = publish_retained(
            state,
            scenario.widening_candidate,
            scenario.widening_metadata,
        )
        self.assertFalse(rejected.decision.accepted)
        self.assertEqual(rejected.state, state)

        # Once the last executable root disappears, those old live-send
        # obligations are no longer part of this abstract owner set.
        released = drop_owner(state, "exact:report-exact")
        accepted = publish_retained(
            released,
            scenario.widening_candidate,
            scenario.widening_metadata,
        )
        self.assertTrue(accepted.decision.accepted)
        self.assertEqual(
            accepted.state.current.resolved.world_id,
            "Wbad",
        )

    def test_exact_handle_roots_old_body_until_release(self):
        scenario = build_paper_scenario()
        state = retention_from_configuration(scenario.initial_configuration)
        state = drop_owner(state, "code:report-code")
        state = add_owner(
            state,
            owner_for_exact_handle(_report_handle(scenario)),
        )

        kept = collect_unreachable(state)
        self.assertNotIn(
            scenario.old_caller.body_id,
            kept.collected_body_ids,
        )
        self.assertIn(
            scenario.old_caller,
            kept.state.bodies,
        )

        released = drop_owner(kept.state, "exact:report-exact")
        collected = collect_unreachable(released)
        self.assertIn(
            scenario.old_caller.body_id,
            collected.collected_body_ids,
        )
        self.assertNotIn(
            scenario.old_caller,
            collected.state.bodies,
        )

    def test_frozen_family_roots_retired_world_until_snapshot_release(self):
        scenario = build_paper_scenario()
        snapshot = acquire_frozen_family(
            scenario.initial_configuration,
            snapshot_id="describe-family",
            selector="describe",
        )
        state = retention_from_configuration(scenario.initial_configuration)
        state = add_owner(
            state,
            owner_for_frozen_family(
                snapshot,
                scenario.initial_configuration.bodies,
            ),
        )

        published = publish_retained(
            state,
            scenario.safe_candidate,
            scenario.safe_metadata,
            new_bodies=scenario.safe_new_bodies,
        )
        self.assertTrue(published.decision.accepted)
        self.assertEqual(
            tuple(
                world.resolved.world_id
                for world in published.state.retired_worlds
            ),
            ("W0",),
        )

        kept = collect_unreachable(published.state)
        self.assertEqual(
            tuple(
                world.resolved.world_id
                for world in kept.state.retired_worlds
            ),
            ("W0",),
        )
        self.assertEqual(kept.collected_world_ids, ())

        released = drop_owner(
            kept.state,
            "family:describe-family",
        )
        collected = collect_unreachable(released)
        self.assertIn("W0", collected.collected_world_ids)
        self.assertEqual(collected.state.retired_worlds, ())


if __name__ == "__main__":
    unittest.main()
