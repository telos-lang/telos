"""Authored frozen-handle and snapshot controls. Intentionally not executed here."""

import unittest

from .handles import (
    ExactMethodHandle,
    acquire_exact_method,
    acquire_frozen_family,
    invoke_exact_method,
    resolve_frozen,
    resolve_live,
)
from .machine import (
    Evaluate,
    StepKind,
    program_step,
    publication_step,
)
from .projection import ResolvedBinding
from .scenarios import build_paper_scenario
from .semantic import ExactCall


class HandleModelTests(unittest.TestCase):
    def test_exact_handle_keeps_old_binding_after_compatible_publication(self):
        scenario = build_paper_scenario()
        call = ExactCall("Dog", "describe", (), None)

        acquired = acquire_exact_method(
            scenario.initial_configuration,
            call,
            handle_id="dog-exact",
        )
        self.assertTrue(acquired.decision.accepted)
        self.assertIsNotNone(acquired.handle)
        assert acquired.handle is not None
        self.assertEqual(acquired.handle.binding.arm_id, "describe-old-arm")
        self.assertEqual(acquired.handle.body.body_id, "describe-old-body")

        published = publication_step(
            scenario.initial_configuration,
            scenario.safe_candidate,
            scenario.safe_metadata,
            new_bodies=scenario.safe_new_bodies,
            new_registrations=scenario.safe_new_registrations,
        )
        self.assertTrue(published.decision.accepted)

        live = resolve_live(published.configuration, call)
        self.assertTrue(live.decision.accepted)
        self.assertIsNotNone(live.binding)
        assert live.binding is not None
        self.assertEqual(live.binding.arm_id, "describe-dog-arm")

        invoked = invoke_exact_method(
            published.configuration,
            acquired.handle,
            scenario.initial_configuration.control.environment[0],
            (),
        )
        self.assertTrue(invoked.decision.accepted)
        self.assertIsNotNone(invoked.configuration)
        assert invoked.configuration is not None
        self.assertIsInstance(invoked.configuration.control, Evaluate)
        assert isinstance(invoked.configuration.control, Evaluate)
        self.assertEqual(
            invoked.configuration.control.owner_body_id,
            "describe-old-body",
        )

    def test_frozen_family_keeps_w0_while_live_resolution_uses_w1(self):
        scenario = build_paper_scenario()
        call = ExactCall("Dog", "describe", (), None)
        snapshot = acquire_frozen_family(
            scenario.initial_configuration,
            snapshot_id="describe-family",
            selector="describe",
        )

        published = publication_step(
            scenario.initial_configuration,
            scenario.safe_candidate,
            scenario.safe_metadata,
            new_bodies=scenario.safe_new_bodies,
            new_registrations=scenario.safe_new_registrations,
        )
        self.assertTrue(published.decision.accepted)

        frozen = resolve_frozen(snapshot, call)
        live = resolve_live(published.configuration, call)
        self.assertTrue(frozen.decision.accepted)
        self.assertTrue(live.decision.accepted)
        self.assertIsNotNone(frozen.binding)
        self.assertIsNotNone(live.binding)
        assert frozen.binding is not None and live.binding is not None
        self.assertEqual(frozen.binding.arm_id, "describe-old-arm")
        self.assertEqual(live.binding.arm_id, "describe-dog-arm")

    def test_exact_old_body_can_start_nested_live_send_in_invocation_world(self):
        scenario = build_paper_scenario()

        # The report body itself is not selected by the describe family, so
        # construct the exact frozen executable descriptor directly. Its body
        # is old, but its nested ordinary Send dependencies remain live.
        handle = ExactMethodHandle(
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

        published = publication_step(
            scenario.initial_configuration,
            scenario.safe_candidate,
            scenario.safe_metadata,
            new_bodies=scenario.safe_new_bodies,
            new_registrations=scenario.safe_new_registrations,
        )
        self.assertTrue(published.decision.accepted)

        invoked = invoke_exact_method(
            published.configuration,
            handle,
            scenario.initial_configuration.control.environment[0],
            (),
        )
        self.assertTrue(invoked.decision.accepted)
        self.assertIsNotNone(invoked.configuration)
        assert invoked.configuration is not None

        # First machine step enters the old report body's Let. The next step
        # captures its nested ordinary describe send from current W1.
        first = program_step(invoked.configuration)
        self.assertEqual(first.kind, StepKind.STEPPED)
        self.assertEqual(first.label, "let")
        second = program_step(first.configuration)
        self.assertEqual(second.kind, StepKind.STEPPED)
        self.assertEqual(second.label, "capture")
        self.assertEqual(
            second.configuration.control.lease.world.resolved.world_id,
            "W1",
        )


if __name__ == "__main__":
    unittest.main()
