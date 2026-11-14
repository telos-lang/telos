"""Authored mixed-world machine controls. Intentionally not executed here."""

import unittest

from .machine import (
    Captured,
    Evaluate,
    Returned,
    StepKind,
    is_terminal,
    program_step,
    publication_step,
    terminal_result_within_bound,
)
from .decisions import DecisionKind, ReasonCode
from .scenarios import build_paper_scenario


class MixedWorldMachineTests(unittest.TestCase):
    def step(self, configuration, label):
        result = program_step(configuration)
        self.assertEqual(result.kind, StepKind.STEPPED)
        self.assertEqual(result.label, label)
        return result.configuration

    def test_captured_send_stays_old_while_later_send_uses_new_world(self):
        scenario = build_paper_scenario()
        configuration = scenario.initial_configuration

        configuration = self.step(configuration, "let")
        configuration = self.step(configuration, "capture")
        self.assertIsInstance(configuration.control, Captured)
        assert isinstance(configuration.control, Captured)
        self.assertEqual(configuration.control.lease.world.resolved.world_id, "W0")
        captured_before_publish = configuration.control

        published = publication_step(
            configuration,
            scenario.safe_candidate,
            scenario.safe_metadata,
            new_bodies=scenario.safe_new_bodies,
            new_registrations=scenario.safe_new_registrations,
        )
        self.assertTrue(published.decision.accepted)
        configuration = published.configuration
        self.assertEqual(configuration.root.current.resolved.world_id, "W1")
        self.assertEqual(configuration.root.epoch, 1)
        self.assertEqual(configuration.control, captured_before_publish)
        self.assertIn(scenario.old_caller, configuration.bodies)

        # The already-captured send resolves through W0 after W1 is current.
        configuration = self.step(configuration, "invoke")
        self.assertIsInstance(configuration.control, Evaluate)
        assert isinstance(configuration.control, Evaluate)
        self.assertEqual(configuration.control.owner_body_id, "describe-old-body")
        self.assertEqual(configuration.root.current.resolved.world_id, "W1")

        configuration = self.step(configuration, "return")
        configuration = self.step(configuration, "return-to-caller")
        configuration = self.step(configuration, "resume-let")

        # The second send belongs to the same old caller activation but captures
        # the now-current W1.
        configuration = self.step(configuration, "capture")
        self.assertIsInstance(configuration.control, Captured)
        assert isinstance(configuration.control, Captured)
        self.assertEqual(configuration.control.lease.world.resolved.world_id, "W1")

        configuration = self.step(configuration, "invoke")
        self.assertIsInstance(configuration.control, Evaluate)
        assert isinstance(configuration.control, Evaluate)
        self.assertEqual(configuration.control.owner_body_id, "describe-dog-body")

        configuration = self.step(configuration, "return")
        configuration = self.step(configuration, "return-to-caller")
        self.assertTrue(is_terminal(configuration))
        self.assertIsInstance(configuration.control, Returned)
        assert isinstance(configuration.control, Returned)
        self.assertEqual(configuration.control.value.type_id, "DogText")
        self.assertTrue(terminal_result_within_bound(configuration))

    def test_result_widening_publication_is_atomic_rejection(self):
        scenario = build_paper_scenario()
        before = scenario.initial_configuration
        result = publication_step(
            before,
            scenario.widening_candidate,
            scenario.widening_metadata,
            new_bodies=scenario.widening_new_bodies,
            new_registrations=scenario.widening_new_registrations,
        )
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.RESULT_WIDENING.value,
            result.decision.reasons,
        )
        self.assertIs(result.configuration, before)
        self.assertEqual(result.configuration.root.epoch, 0)
        self.assertEqual(
            result.configuration.root.current.resolved.world_id,
            "W0",
        )

    def test_failed_publication_cannot_retarget_existing_capture(self):
        scenario = build_paper_scenario()
        configuration = self.step(scenario.initial_configuration, "let")
        configuration = self.step(configuration, "capture")
        assert isinstance(configuration.control, Captured)
        lease = configuration.control.lease

        rejected = publication_step(
            configuration,
            scenario.widening_candidate,
            scenario.widening_metadata,
            new_bodies=scenario.widening_new_bodies,
            new_registrations=scenario.widening_new_registrations,
        )
        self.assertFalse(rejected.decision.accepted)
        self.assertIs(rejected.configuration, configuration)
        assert isinstance(rejected.configuration.control, Captured)
        self.assertEqual(rejected.configuration.control.lease, lease)

        invoked = program_step(rejected.configuration)
        self.assertEqual(invoked.kind, StepKind.STEPPED)
        self.assertEqual(invoked.label, "invoke")
        self.assertIsInstance(invoked.configuration.control, Evaluate)
        assert isinstance(invoked.configuration.control, Evaluate)
        self.assertEqual(
            invoked.configuration.control.owner_body_id,
            "describe-old-body",
        )


if __name__ == "__main__":
    unittest.main()
