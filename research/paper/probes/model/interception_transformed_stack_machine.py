"""Operational transformed result-only stack composition for P3.

This module extends the finite nested-interception driver without weakening the
ordinary same-surface stack machine. A mapped frame may transform its handler
return, but a nested child proxy still returns into the enclosing Proceed and
therefore must satisfy the enclosing retained source Arm result.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

from __future__ import annotations

from dataclasses import dataclass

from .interception_machine import (
    DoneState,
    HandlerState,
    MachineContext,
    MachineSpec,
    MachineState,
    Proceed,
    RejectedState,
    StackContinuation,
    StackMachineRun,
    StackMachineState,
    StackStepOutcome,
    StubState,
    TargetState,
    build_machine_context,
    start_stack,
    state_invariant,
    step,
)
from .interception_transformed_stack import (
    check_transformed_stack_boundaries,
)


@dataclass(frozen=True)
class TransformedHandoff:
    ok: bool
    context: MachineContext | None = None
    bypass: bool = False
    reasons: tuple[str, ...] = ()


def build_transformed_stack_handoff(
    outer: MachineContext,
    inner_spec: MachineSpec,
    proceed: Proceed,
) -> TransformedHandoff:
    """Build one child layer under an enclosing Proceed.

    The inner site describes the child proxy's source-facing contract. It must
    be exactly the retained source Arm of the outer invocation. Separately, the
    child caller-visible semantic result alternatives must all refine that same
    source Arm result before the child can stand in for the outer target.
    """

    reasons: list[str] = []
    if not outer.invariant():
        reasons.append("TSTACK_OUTER_CONTEXT_INVALID")
    if outer.spec.target_world != inner_spec.source_world:
        reasons.append("TSTACK_TARGET_SOURCE_WORLD_MISMATCH")

    expected_arguments = (
        outer.spec.exact_call.arguments
        if proceed.arguments is None
        else proceed.arguments
    )
    if inner_spec.exact_call.receiver != outer.spec.target_receiver:
        reasons.append("TSTACK_EXACT_RECEIVER_NOT_OUTER_TARGET")
    if inner_spec.exact_call.selector != outer.invocation.arm.selector:
        reasons.append("TSTACK_EXACT_SELECTOR_NOT_OUTER_ARM")
    if inner_spec.exact_call.generic != outer.invocation.arm.generic:
        reasons.append("TSTACK_EXACT_GENERIC_NOT_OUTER_ARM")
    if inner_spec.exact_call.arguments != expected_arguments:
        reasons.append("TSTACK_EXACT_ARGUMENTS_NOT_PROCEED_ARGUMENTS")

    if reasons:
        return TransformedHandoff(
            False,
            reasons=tuple(sorted(set(reasons))),
        )

    built = build_machine_context(inner_spec)
    if not built.ok or built.context is None:
        return TransformedHandoff(
            False,
            reasons=tuple(
                "TSTACK_INNER_" + reason
                for reason in built.reasons
            ),
        )

    inner = built.context
    boundary = check_transformed_stack_boundaries((outer, inner))
    if not boundary.ok:
        return TransformedHandoff(
            False,
            reasons=tuple(
                "TSTACK_" + reason
                for reason in boundary.reasons
            ),
        )

    return TransformedHandoff(
        True,
        context=inner,
        bypass=built.bypass,
        reasons=built.reasons,
    )


def transformed_stack_state_invariant(
    state: StackMachineState,
) -> bool:
    """Invariant for the transformed-stack driver."""

    if not state.specs:
        return False
    if state.depth < 0 or state.depth >= len(state.specs):
        return False
    if not state_invariant(state.active):
        return False

    depths = tuple(
        continuation.depth
        for continuation in state.continuations
    )
    if depths != tuple(sorted(depths)):
        return False
    if any(
        depth < 0 or depth >= state.depth
        for depth in depths
    ):
        return False
    if any(
        not continuation.context.invariant()
        for continuation in state.continuations
    ):
        return False

    if isinstance(state.active, (StubState, RejectedState)):
        return not state.continuations

    active_context = state.active.context
    contexts = tuple(
        continuation.context
        for continuation in state.continuations
    ) + (active_context,)
    return check_transformed_stack_boundaries(contexts).ok


def _rejected_state(
    state: StackMachineState,
    reasons: tuple[str, ...],
) -> StackStepOutcome:
    return StackStepOutcome(
        StackMachineState(
            specs=state.specs,
            depth=state.depth,
            active=RejectedState(
                tuple(sorted(set(reasons)))
            ),
            continuations=state.continuations,
        ),
        True,
        "transformed_stack_reject",
    )


def _enter_transformed_child(
    state: StackMachineState,
    handler: HandlerState,
    proceed: Proceed,
) -> StackStepOutcome:
    next_depth = state.depth + 1
    if next_depth >= len(state.specs):
        raise ValueError("no next transformed stack layer")

    built = build_transformed_stack_handoff(
        handler.context,
        state.specs[next_depth],
        proceed,
    )
    if not built.ok or built.context is None:
        return _rejected_state(state, built.reasons)

    continuation = StackContinuation(
        depth=state.depth,
        context=handler.context,
        remaining=handler.remaining[1:],
        last_before_proceed=handler.last_target_result,
    )
    continuations = state.continuations + (continuation,)
    inner = built.context

    if built.bypass:
        if not inner.caller_accepts(
            inner.entry_target_arm.result
        ):
            return _rejected_state(
                StackMachineState(
                    state.specs,
                    next_depth,
                    RejectedState(()),
                    continuations,
                ),
                ("TSTACK_FINAL_BYPASS_RESULT_OUTSIDE_CALLER",),
            )
        active: MachineState = TargetState(
            context=inner,
            remaining=(),
            target_arm=inner.entry_target_arm,
            return_to_caller=True,
        )
        event = "transformed_stack_final_bypass"
    else:
        active = HandlerState(
            context=inner,
            remaining=inner.spec.program.instructions,
        )
        event = "transformed_stack_interception_enter"

    return StackStepOutcome(
        StackMachineState(
            specs=state.specs,
            depth=next_depth,
            active=active,
            continuations=continuations,
        ),
        True,
        event,
    )


def transformed_stack_step(
    state: StackMachineState,
) -> StackStepOutcome:
    """Take one operational step of a result-only transformed stack."""

    active = state.active
    if isinstance(active, RejectedState):
        return StackStepOutcome(state, False, "terminal")

    if isinstance(active, DoneState):
        if not state.continuations:
            return StackStepOutcome(state, False, "terminal")

        continuation = state.continuations[-1]
        graph = continuation.context.spec.source_world.graph

        # The child is the target of the suspended Proceed. Its caller-visible
        # result resumes the parent only through the parent's retained source
        # Arm contract, never through the parent's transformed HandlerBound.
        if not graph.is_subtype(
            active.result_type,
            continuation.context.invocation.arm.result,
        ):
            return _rejected_state(
                StackMachineState(
                    specs=state.specs,
                    depth=continuation.depth,
                    active=active,
                    continuations=state.continuations[:-1],
                ),
                ("TSTACK_RETURN_WIDENS_OUTER_SOURCE_ARM",),
            )

        resumed = HandlerState(
            context=continuation.context,
            remaining=continuation.remaining,
            last_target_result=active.result_type,
        )
        return StackStepOutcome(
            StackMachineState(
                specs=state.specs,
                depth=continuation.depth,
                active=resumed,
                continuations=state.continuations[:-1],
            ),
            True,
            "transformed_stack_return_to_outer_handler",
        )

    if (
        isinstance(active, HandlerState)
        and active.remaining
        and isinstance(active.remaining[0], Proceed)
        and state.depth + 1 < len(state.specs)
    ):
        return _enter_transformed_child(
            state,
            active,
            active.remaining[0],
        )

    outcome = step(active)
    return StackStepOutcome(
        StackMachineState(
            specs=state.specs,
            depth=state.depth,
            active=outcome.state,
            continuations=state.continuations,
        ),
        outcome.advanced,
        outcome.event,
    )


def run_transformed_stack_to_terminal(
    specs: tuple[MachineSpec, ...],
    *,
    max_steps: int = 256,
) -> StackMachineRun:
    """Run the authored finite transformed-stack driver to a terminal state."""

    state = start_stack(specs)
    events: list[str] = []
    invariant_holds = transformed_stack_state_invariant(state)

    for index in range(max_steps):
        outcome = transformed_stack_step(state)
        if not outcome.advanced:
            return StackMachineRun(
                terminal=state,
                events=tuple(events),
                invariant_holds=invariant_holds,
                steps=index,
            )
        state = outcome.state
        events.append(outcome.event)
        invariant_holds = (
            invariant_holds
            and transformed_stack_state_invariant(state)
        )
        if (
            isinstance(state.active, (DoneState, RejectedState))
            and not state.continuations
        ):
            return StackMachineRun(
                terminal=state,
                events=tuple(events),
                invariant_holds=invariant_holds,
                steps=index + 1,
            )

    return StackMachineRun(
        terminal=StackMachineState(
            specs=state.specs,
            depth=state.depth,
            active=RejectedState(
                ("TRANSFORMED_STACK_STEP_LIMIT",)
            ),
            continuations=state.continuations,
        ),
        events=tuple(events),
        invariant_holds=False,
        steps=max_steps,
    )
