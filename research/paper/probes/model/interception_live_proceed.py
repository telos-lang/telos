"""Escaped live-world Proceed composition over the shared P1/P3 finite model.

This module composes two already-authored ideas instead of inventing a second
publication or dispatch mechanism:

* P3: an escaped Proceed retains the selected source Arm contract and performs
  fresh target selection when invoked;
* P1: a live dependency must remain registered so every accepted later world
  continues to satisfy that call contract.

The capability therefore registers an Arm-derived CallCert while live. A later
invocation selects in MachineState.current, not in the world in which the
Invocation was originally captured.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

from __future__ import annotations

from dataclasses import dataclass

from .core import (
    CallCert,
    CodeImage,
    MachineState,
    TypeId,
    register_code,
)
from .interception import (
    InvocationEvidence,
    ProceedSelection,
    proceed_reselect,
)


@dataclass(frozen=True)
class LiveProceedCapability:
    capability_id: str
    surface: TypeId
    invocation: InvocationEvidence
    dependency: CallCert
    captured_epoch: int


@dataclass(frozen=True)
class LiveProceedRetention:
    accepted: bool
    state: MachineState
    capability: LiveProceedCapability | None = None
    reasons: tuple[str, ...] = ()


@dataclass(frozen=True)
class LiveProceedInvocation:
    ok: bool
    selected: ProceedSelection | None = None
    world_epoch: int | None = None
    reasons: tuple[str, ...] = ()


@dataclass(frozen=True)
class LiveProceedRelease:
    released: bool
    state: MachineState
    reasons: tuple[str, ...] = ()


def arm_call_certificate(
    *,
    surface: TypeId,
    invocation: InvocationEvidence,
    cert_id: str,
) -> CallCert:
    """Turn the retained source Arm into the P1 live-send obligation."""

    return CallCert(
        receiver_bound=surface,
        selector=invocation.arm.selector,
        argument_bounds=invocation.arm.arguments,
        result_bound=invocation.arm.result,
        generic_descriptor=invocation.arm.generic,
        cert_id=cert_id,
    )


def retain_live_proceed(
    state: MachineState,
    *,
    capability_id: str,
    surface: TypeId,
    invocation: InvocationEvidence,
) -> LiveProceedRetention:
    """Register the escaped capability's Arm contract as a live dependency."""

    dependency = arm_call_certificate(
        surface=surface,
        invocation=invocation,
        cert_id="proceed:" + capability_id,
    )
    transition = register_code(
        state,
        CodeImage(
            code_id="proceed-capability:" + capability_id,
            dependencies=(dependency,),
        ),
    )
    if not transition.accepted:
        return LiveProceedRetention(
            False,
            state,
            reasons=transition.reasons,
        )

    return LiveProceedRetention(
        True,
        transition.state,
        LiveProceedCapability(
            capability_id=capability_id,
            surface=surface,
            invocation=invocation,
            dependency=dependency,
            captured_epoch=state.epoch,
        ),
    )


def _dependency_is_live(
    state: MachineState,
    capability: LiveProceedCapability,
) -> bool:
    return any(
        image.code_id
        == "proceed-capability:" + capability.capability_id
        and capability.dependency in image.dependencies
        for image in state.loaded_code
    )


def invoke_live_proceed(
    state: MachineState,
    capability: LiveProceedCapability,
    *,
    target_receiver: TypeId,
    arguments: tuple[TypeId, ...] | None = None,
) -> LiveProceedInvocation:
    """Invoke an escaped Proceed against the current accepted world.

    The source Arm contract and fixed generic descriptor come from the retained
    invocation. Target selection comes from state.current.
    """

    if not _dependency_is_live(state, capability):
        return LiveProceedInvocation(
            False,
            reasons=("LIVE_PROCEED_DEPENDENCY_NOT_RETAINED",),
        )

    selected = proceed_reselect(
        state.current,
        capability.invocation,
        target_receiver=target_receiver,
        arguments=arguments,
    )
    if not selected.ok:
        return LiveProceedInvocation(
            False,
            selected=selected,
            world_epoch=state.epoch,
            reasons=selected.reasons,
        )

    return LiveProceedInvocation(
        True,
        selected=selected,
        world_epoch=state.epoch,
    )



def release_live_proceed(
    state: MachineState,
    capability: LiveProceedCapability,
) -> LiveProceedRelease:
    """Retire an escaped Proceed dependency from the live publication registry.

    The paper model represents the lease as a synthetic CodeImage. Releasing the
    capability removes exactly that image and leaves all unrelated dependencies
    intact. A later publication is therefore checked only against dependencies
    that are still live.
    """

    code_id = "proceed-capability:" + capability.capability_id
    matches = tuple(
        image for image in state.loaded_code if image.code_id == code_id
    )
    if len(matches) != 1:
        return LiveProceedRelease(
            False,
            state,
            ("LIVE_PROCEED_DEPENDENCY_NOT_RETAINED",),
        )

    remaining = tuple(
        image for image in state.loaded_code if image.code_id != code_id
    )
    return LiveProceedRelease(
        True,
        MachineState(
            state.epoch + 1,
            state.current,
            remaining,
        ),
    )
