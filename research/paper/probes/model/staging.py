"""Private candidate staging and failure-atomic publication controls.

This module does not simulate production allocation or initialization. It models
one critical paper law: no candidate state becomes authoritative before the
single publication boundary. Every injected pre-commit failure, cancellation,
stale-generation result, or validator refusal returns the original
Configuration unchanged.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum

from .core import DispatchWorld
from .decisions import Decision, ReasonCode, WorkBudget
from .machine import (
    Body,
    CodeRegistration,
    Configuration,
    PublicationResult,
    publication_step,
)
from .projection import BindingMetadata


class CandidateStage(Enum):
    ARTIFACT_DECODE = "artifact-decode"
    CANONICAL_RELOCATION = "canonical-relocation"
    BODY_CHECK = "body-check"
    ROUTE_FORMATION = "route-formation"
    GUARD_EVALUATION = "guard-evaluation"
    CERTIFICATE_ENUMERATION = "certificate-enumeration"
    REVERSE_INDEX = "reverse-index"
    ALLOCATION = "allocation"
    INITIALIZER_STAGING = "initializer-staging"
    COMMIT_COMPARE = "commit-compare"
    OWNERSHIP_TRANSFER = "ownership-transfer"


@dataclass(frozen=True)
class PrivateCandidate:
    base_epoch: int
    world: DispatchWorld
    metadata: tuple[BindingMetadata, ...]
    new_bodies: tuple[Body, ...] = ()
    new_registrations: tuple[CodeRegistration, ...] = ()


@dataclass(frozen=True)
class PublishedObservation:
    epoch: int
    world_id: str
    registry_code_ids: tuple[str, ...]
    body_ids: tuple[str, ...]


@dataclass(frozen=True)
class StagingResult:
    decision: Decision
    configuration: Configuration
    failed_stage: CandidateStage | None = None


def observe(configuration: Configuration) -> PublishedObservation:
    return PublishedObservation(
        epoch=configuration.root.epoch,
        world_id=configuration.root.current.resolved.world_id,
        registry_code_ids=tuple(
            registration.code_id
            for registration in configuration.root.registry
        ),
        body_ids=tuple(body.body_id for body in configuration.bodies),
    )


def stage_candidate(
    configuration: Configuration,
    world: DispatchWorld,
    metadata: tuple[BindingMetadata, ...],
    *,
    new_bodies: tuple[Body, ...] = (),
    new_registrations: tuple[CodeRegistration, ...] = (),
) -> PrivateCandidate:
    """Capture immutable candidate inputs without mutating published state."""

    return PrivateCandidate(
        base_epoch=configuration.root.epoch,
        world=world,
        metadata=metadata,
        new_bodies=new_bodies,
        new_registrations=new_registrations,
    )


def _injected_rejection(
    configuration: Configuration,
    stage: CandidateStage,
) -> StagingResult:
    return StagingResult(
        Decision.reject(
            ReasonCode.INJECTED_FAILURE,
            f"INJECTED_FAILURE:{stage.value}",
        ),
        configuration,
        stage,
    )


def _cancelled(
    configuration: Configuration,
    stage: CandidateStage,
) -> StagingResult:
    return StagingResult(
        Decision.unknown(
            ReasonCode.CANCELLED,
            f"CANCELLED:{stage.value}",
        ),
        configuration,
        stage,
    )


def attempt_publication(
    configuration: Configuration,
    candidate: PrivateCandidate,
    *,
    fail_at: CandidateStage | None = None,
    cancel_at: CandidateStage | None = None,
    expected_epoch: int | None = None,
    budget: WorkBudget | None = None,
) -> StagingResult:
    """Run an abstract staged transaction with one atomic publication point."""

    if fail_at is not None and cancel_at is not None:
        raise ValueError("choose fail_at or cancel_at, not both")

    expected = candidate.base_epoch if expected_epoch is None else expected_epoch

    for stage in CandidateStage:
        if fail_at is stage:
            return _injected_rejection(configuration, stage)
        if cancel_at is stage:
            return _cancelled(configuration, stage)

        if stage is CandidateStage.COMMIT_COMPARE:
            if configuration.root.epoch != expected:
                return StagingResult(
                    Decision.reject(ReasonCode.STALE_GENERATION),
                    configuration,
                    stage,
                )

    # All candidate construction and failure hooks completed privately. The
    # existing publication_step is the one authority-changing operation.
    result: PublicationResult = publication_step(
        configuration,
        candidate.world,
        candidate.metadata,
        new_bodies=candidate.new_bodies,
        new_registrations=candidate.new_registrations,
        budget=budget,
    )
    return StagingResult(
        result.decision,
        result.configuration,
        None if result.decision.accepted else CandidateStage.OWNERSHIP_TRANSFER,
    )


def failure_matrix(
    configuration: Configuration,
    candidate: PrivateCandidate,
) -> tuple[tuple[CandidateStage, StagingResult], ...]:
    """Return one injected pre-commit failure result for every modeled stage."""

    return tuple(
        (
            stage,
            attempt_publication(
                configuration,
                candidate,
                fail_at=stage,
            ),
        )
        for stage in CandidateStage
    )
