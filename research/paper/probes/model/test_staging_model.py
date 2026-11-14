"""Authored failure-atomic staging controls. Intentionally not executed here."""

import unittest

from .decisions import DecisionKind, ReasonCode, WorkBudget
from .scenarios import build_paper_scenario
from .staging import (
    CandidateStage,
    attempt_publication,
    failure_matrix,
    observe,
    stage_candidate,
)


class StagingModelTests(unittest.TestCase):
    def safe_candidate(self):
        scenario = build_paper_scenario()
        staged = stage_candidate(
            scenario.initial_configuration,
            scenario.safe_candidate,
            scenario.safe_metadata,
            new_bodies=scenario.safe_new_bodies,
            new_registrations=scenario.safe_new_registrations,
        )
        return scenario, staged

    def test_every_injected_stage_failure_preserves_published_observation(self):
        scenario, staged = self.safe_candidate()
        before = observe(scenario.initial_configuration)

        for stage, result in failure_matrix(
            scenario.initial_configuration,
            staged,
        ):
            with self.subTest(stage=stage.value):
                self.assertEqual(result.decision.kind, DecisionKind.REJECT)
                self.assertIs(result.configuration, scenario.initial_configuration)
                self.assertEqual(observe(result.configuration), before)
                self.assertEqual(result.failed_stage, stage)
                self.assertIn(
                    ReasonCode.INJECTED_FAILURE.value,
                    result.decision.reasons,
                )

    def test_cancellation_is_unknown_and_never_changes_authority(self):
        scenario, staged = self.safe_candidate()
        before = observe(scenario.initial_configuration)

        result = attempt_publication(
            scenario.initial_configuration,
            staged,
            cancel_at=CandidateStage.GUARD_EVALUATION,
        )
        self.assertEqual(result.decision.kind, DecisionKind.UNKNOWN)
        self.assertIn(ReasonCode.CANCELLED.value, result.decision.reasons)
        self.assertIs(result.configuration, scenario.initial_configuration)
        self.assertEqual(observe(result.configuration), before)

    def test_stale_generation_is_rejected_without_visibility(self):
        scenario, staged = self.safe_candidate()
        before = observe(scenario.initial_configuration)

        result = attempt_publication(
            scenario.initial_configuration,
            staged,
            expected_epoch=scenario.initial_configuration.root.epoch + 1,
        )
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.STALE_GENERATION.value,
            result.decision.reasons,
        )
        self.assertIs(result.configuration, scenario.initial_configuration)
        self.assertEqual(observe(result.configuration), before)

    def test_budget_exhaustion_is_nonaccepting_and_atomic(self):
        scenario, staged = self.safe_candidate()
        before = observe(scenario.initial_configuration)

        result = attempt_publication(
            scenario.initial_configuration,
            staged,
            budget=WorkBudget(remaining=0),
        )
        self.assertEqual(result.decision.kind, DecisionKind.UNKNOWN)
        self.assertIn(
            ReasonCode.RESOURCE_EXHAUSTED.value,
            result.decision.reasons,
        )
        self.assertIs(result.configuration, scenario.initial_configuration)
        self.assertEqual(observe(result.configuration), before)

    def test_success_changes_authority_once_after_private_staging(self):
        scenario, staged = self.safe_candidate()
        result = attempt_publication(
            scenario.initial_configuration,
            staged,
        )
        self.assertTrue(result.decision.accepted)
        self.assertIsNot(result.configuration, scenario.initial_configuration)
        self.assertEqual(result.configuration.root.epoch, 1)
        self.assertEqual(
            result.configuration.root.current.resolved.world_id,
            "W1",
        )

    def test_failed_candidate_does_not_poison_later_valid_publication(self):
        scenario, staged = self.safe_candidate()

        failed = attempt_publication(
            scenario.initial_configuration,
            staged,
            fail_at=CandidateStage.ALLOCATION,
        )
        self.assertFalse(failed.decision.accepted)
        self.assertIs(failed.configuration, scenario.initial_configuration)

        recovered = attempt_publication(
            failed.configuration,
            staged,
        )
        self.assertTrue(recovered.decision.accepted)
        self.assertEqual(
            recovered.configuration.root.current.resolved.world_id,
            "W1",
        )


if __name__ == "__main__":
    unittest.main()
