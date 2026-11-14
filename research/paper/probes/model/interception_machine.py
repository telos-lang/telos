"""Fixed-surface small-step machine for typed interception research.

This is a type-level operational model. It deliberately does not execute Telos
method bodies or user handler code. Instead, a finite HandlerProgram exposes
the control decisions relevant to the P3 metatheory:

* return a value of a declared type;
* issue Proceed with unchanged or replacement argument types; or
* return the most recent target result.

All route selection is delegated to the shared dispatch model through
construct_interception_entry() and proceed_reselect(). There is no second
selector in this file.

"Fixed world" here means the source/proxy surface and target surface inputs are
immutable for one machine run. They may be distinct surface projections over
one fixed type/generic universe. Live publication and escaped Proceed are P1
composition work, not modeled here.

Status: AUTHORED_NOT_RUN.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import TypeAlias

from .core import (
    CallCert,
    DispatchKey,
    DispatchWorld,
    RouteEntry,
    RouteKey,
    TypeId,
    check_call,
)
from .interception import (
    ArmKey,
    FinalityIndex,
    InvocationEvidence,
    ResultMappedRoute,
    ResultRekey,
    build_result_mapped_route,
    construct_invocation,
    proceed_reselect,
    rekey_in_mapped_route,
    transformed_static_result_alternatives,
)


@dataclass(frozen=True)
class ReturnType:
    result_type: TypeId


@dataclass(frozen=True)
class Proceed:
    arguments: tuple[TypeId, ...] | None = None


@dataclass(frozen=True)
class ReturnLast:
    pass


HandlerInstruction: TypeAlias = ReturnType | Proceed | ReturnLast


@dataclass(frozen=True)
class HandlerProgram:
    instructions: tuple[HandlerInstruction, ...]

    def locally_well_typed(
        self,
        world: DispatchWorld,
        handler_result_bound: TypeId,
    ) -> bool:
        """Check the context-free part of handler typing.

        ReturnLast is context-sensitive because its type is supplied by the
        immediately preceding target return. The transition rule checks it at
        the point where it executes.
        """

        if not self.instructions:
            return False
        return all(
            not isinstance(instruction, ReturnType)
            or world.graph.is_subtype(
                instruction.result_type,
                handler_result_bound,
            )
            for instruction in self.instructions
        )


@dataclass(frozen=True)
class MachineSpec:
    source_world: DispatchWorld
    target_world: DispatchWorld
    site_cert: CallCert
    exact_call: DispatchKey
    target_receiver: TypeId
    program: HandlerProgram
    finality: FinalityIndex = FinalityIndex()
    result_mapping: ResultRekey | None = None


@dataclass(frozen=True)
class MachineContext:
    spec: MachineSpec
    invocation: InvocationEvidence
    entry_target_arm: ArmKey
    target_final: bool
    handler_result_bound: TypeId
    caller_result_bounds: tuple[TypeId, ...]
    mapped_route: ResultMappedRoute | None = None

    def caller_accepts(self, result_type: TypeId) -> bool:
        graph = self.spec.source_world.graph
        return any(
            graph.is_subtype(result_type, bound)
            for bound in self.caller_result_bounds
        )

    def invariant(self) -> bool:
        graph = self.spec.source_world.graph
        if self.spec.source_world.graph != self.spec.target_world.graph:
            return False
        if (
            self.spec.source_world.generic_descriptors
            != self.spec.target_world.generic_descriptors
        ):
            return False
        if not graph.is_subtype(
            self.invocation.arm.result,
            self.invocation.site.result,
        ):
            return False
        if not graph.is_subtype(
            self.entry_target_arm.result,
            self.invocation.arm.result,
        ):
            return False
        if (
            self.entry_target_arm.selector
            != self.invocation.arm.selector
            or self.entry_target_arm.generic
            != self.invocation.arm.generic
        ):
            return False
        if not self.caller_accepts(self.handler_result_bound):
            return False
        if not self.spec.program.locally_well_typed(
            self.spec.source_world,
            self.handler_result_bound,
        ):
            return False
        return True


@dataclass(frozen=True)
class ContextConstruction:
    ok: bool
    context: MachineContext | None = None
    bypass: bool = False
    reasons: tuple[str, ...] = ()


def _selected_entry(
    world: DispatchWorld,
    call: DispatchKey,
) -> RouteEntry | None:
    return world.entry(call.receiver, call.selector)


def build_machine_context(spec: MachineSpec) -> ContextConstruction:
    """Construct the fixed-surface operational contract for one stub entry."""

    reasons: list[str] = []
    if spec.source_world.graph != spec.target_world.graph:
        reasons.append("MACHINE_TYPE_UNIVERSE_MISMATCH")
    if (
        spec.source_world.generic_descriptors
        != spec.target_world.generic_descriptors
    ):
        reasons.append("MACHINE_GENERIC_UNIVERSE_MISMATCH")

    checked = check_call(spec.source_world, spec.site_cert)
    if not checked.ok:
        reasons.extend(checked.reasons)

    built = construct_invocation(
        spec.source_world,
        spec.site_cert,
        spec.exact_call,
    )
    if not built.ok or built.evidence is None:
        reasons.extend(built.reasons)

    if reasons or built.evidence is None:
        return ContextConstruction(
            False,
            None,
            False,
            tuple(sorted(set(reasons))),
        )

    invocation = built.evidence
    entry_target = proceed_reselect(
        spec.target_world,
        invocation,
        target_receiver=spec.target_receiver,
    )
    if not entry_target.ok or entry_target.target_arm is None:
        return ContextConstruction(
            False,
            reasons=entry_target.reasons,
        )

    target_route = RouteKey(
        spec.target_receiver,
        invocation.arm.selector,
    )
    target_final = spec.finality.is_final(
        target_route,
        entry_target.target_arm.arm_id,
    )
    mapped_route: ResultMappedRoute | None = None

    if spec.result_mapping is None:
        handler_bound = invocation.arm.result
        caller_bounds = (invocation.site.result,)
    else:
        source_entry = _selected_entry(
            spec.source_world,
            spec.exact_call,
        )
        if source_entry is None:
            return ContextConstruction(
                False,
                reasons=("MACHINE_SOURCE_ENTRY_MISSING",),
            )
        mapped = build_result_mapped_route(
            spec.source_world.graph,
            source_entry,
            spec.result_mapping,
        )
        if not mapped.ok or mapped.route is None:
            return ContextConstruction(
                False,
                reasons=mapped.reasons,
            )
        mapped_route = mapped.route
        rekeyed = rekey_in_mapped_route(
            invocation,
            mapped_route,
        )
        if not rekeyed.ok or rekeyed.target is None:
            return ContextConstruction(
                False,
                reasons=rekeyed.reasons,
            )

        handler_bound = rekeyed.target.result
        try:
            caller_bounds = transformed_static_result_alternatives(
                spec.source_world,
                spec.site_cert,
                spec.result_mapping,
            )
        except (KeyError, ValueError) as error:
            return ContextConstruction(
                False,
                reasons=(
                    "MACHINE_TRANSFORMED_CALLER_RESULT_UNAVAILABLE:"
                    + type(error).__name__,
                ),
            )

        if not caller_bounds:
            return ContextConstruction(
                False,
                reasons=("MACHINE_TRANSFORMED_CALLER_RESULT_EMPTY",),
            )

    context = MachineContext(
        spec=spec,
        invocation=invocation,
        entry_target_arm=entry_target.target_arm,
        target_final=target_final,
        handler_result_bound=handler_bound,
        caller_result_bounds=caller_bounds,
        mapped_route=mapped_route,
    )
    if not context.invariant():
        return ContextConstruction(
            False,
            reasons=("MACHINE_CONTEXT_INVARIANT_FAILED",),
        )

    return ContextConstruction(
        True,
        context,
        bypass=target_final,
        reasons=("TARGET_FINAL_BYPASS",) if target_final else (),
    )


@dataclass(frozen=True)
class StubState:
    spec: MachineSpec


@dataclass(frozen=True)
class StackHandoffState:
    """One same-surface outer-Proceed -> inner-proxy handoff.

    This is deliberately the first composition transition, not a complete
    nested-unwind machine. The outer continuation is retained as context so a
    later stack slice can model return/unwind without reconstructing it.
    """

    outer_context: MachineContext
    inner_spec: MachineSpec


@dataclass(frozen=True)
class HandlerState:
    context: MachineContext
    remaining: tuple[HandlerInstruction, ...]
    last_target_result: TypeId | None = None


@dataclass(frozen=True)
class TargetState:
    context: MachineContext
    remaining: tuple[HandlerInstruction, ...]
    target_arm: ArmKey
    return_to_caller: bool
    last_before_proceed: TypeId | None = None


@dataclass(frozen=True)
class DoneState:
    context: MachineContext
    result_type: TypeId
    bypassed: bool = False


@dataclass(frozen=True)
class RejectedState:
    reasons: tuple[str, ...]


MachineState: TypeAlias = (
    StubState
    | StackHandoffState
    | HandlerState
    | TargetState
    | DoneState
    | RejectedState
)


@dataclass(frozen=True)
class StackContinuation:
    """Suspended outer handler while a deeper same-surface proxy runs."""

    depth: int
    context: MachineContext
    remaining: tuple[HandlerInstruction, ...]
    last_before_proceed: TypeId | None = None


@dataclass(frozen=True)
class StackMachineState:
    """Arbitrary-depth same-surface stack execution state."""

    specs: tuple[MachineSpec, ...]
    depth: int
    active: MachineState
    continuations: tuple[StackContinuation, ...] = ()


@dataclass(frozen=True)
class StackStepOutcome:
    state: StackMachineState
    advanced: bool
    event: str


@dataclass(frozen=True)
class StepOutcome:
    state: MachineState
    advanced: bool
    event: str


def _same_surface_stack_shape(
    outer: MachineContext,
    inner_spec: MachineSpec,
) -> bool:
    """Check Site_inner = Arm_outer for the bounded same-surface handoff."""

    if outer.spec.result_mapping is not None:
        return False
    if inner_spec.result_mapping is not None:
        return False
    if outer.spec.target_world != inner_spec.source_world:
        return False

    arm = outer.invocation.arm
    cert = inner_spec.site_cert
    return (
        cert.selector == arm.selector
        and cert.generic_descriptor == arm.generic
        and cert.argument_bounds == arm.arguments
        and cert.result_bound == arm.result
    )


def build_stack_handoff(
    outer: MachineContext,
    inner_spec: MachineSpec,
) -> ContextConstruction:
    """Construct the next same-surface proxy context from the outer Arm."""

    reasons: list[str] = []
    if not outer.invariant():
        reasons.append("STACK_OUTER_CONTEXT_INVALID")
    if outer.spec.result_mapping is not None or inner_spec.result_mapping is not None:
        reasons.append("STACK_TRANSFORMED_HANDOFF_OUT_OF_SCOPE")
    if outer.spec.target_world != inner_spec.source_world:
        reasons.append("STACK_TARGET_SOURCE_WORLD_MISMATCH")

    arm = outer.invocation.arm
    cert = inner_spec.site_cert
    if cert.selector != arm.selector:
        reasons.append("STACK_SELECTOR_NOT_OUTER_ARM")
    if cert.generic_descriptor != arm.generic:
        reasons.append("STACK_GENERIC_NOT_OUTER_ARM")
    if cert.argument_bounds != arm.arguments:
        reasons.append("STACK_ARGUMENTS_NOT_OUTER_ARM")
    if cert.result_bound != arm.result:
        reasons.append("STACK_RESULT_NOT_OUTER_ARM")

    if reasons:
        return ContextConstruction(
            False,
            reasons=tuple(sorted(set(reasons))),
        )

    built = build_machine_context(inner_spec)
    if not built.ok or built.context is None:
        return built

    if built.context.invocation.site.selector != arm.selector:
        return ContextConstruction(
            False,
            reasons=("STACK_CONSTRUCTED_SITE_SELECTOR_MISMATCH",),
        )
    if built.context.invocation.site.generic != arm.generic:
        return ContextConstruction(
            False,
            reasons=("STACK_CONSTRUCTED_SITE_GENERIC_MISMATCH",),
        )
    if built.context.invocation.site.arguments != arm.arguments:
        return ContextConstruction(
            False,
            reasons=("STACK_CONSTRUCTED_SITE_ARGUMENT_MISMATCH",),
        )
    if built.context.invocation.site.result != arm.result:
        return ContextConstruction(
            False,
            reasons=("STACK_CONSTRUCTED_SITE_RESULT_MISMATCH",),
        )
    return built


def state_invariant(state: MachineState) -> bool:
    if isinstance(state, RejectedState):
        return True
    if isinstance(state, StubState):
        return (
            state.spec.source_world.graph
            == state.spec.target_world.graph
            and state.spec.source_world.generic_descriptors
            == state.spec.target_world.generic_descriptors
        )
    if isinstance(state, StackHandoffState):
        return (
            state.outer_context.invariant()
            and _same_surface_stack_shape(
                state.outer_context,
                state.inner_spec,
            )
        )

    context = state.context
    if not context.invariant():
        return False

    graph = context.spec.source_world.graph
    if isinstance(state, HandlerState):
        return (
            state.last_target_result is None
            or graph.is_subtype(
                state.last_target_result,
                context.invocation.arm.result,
            )
        )
    if isinstance(state, TargetState):
        return (
            state.target_arm.selector
            == context.invocation.arm.selector
            and state.target_arm.generic
            == context.invocation.arm.generic
            and graph.is_subtype(
                state.target_arm.result,
                context.invocation.arm.result,
            )
        )
    if isinstance(state, DoneState):
        return context.caller_accepts(state.result_type)
    return False


def _reject(*reasons: str) -> StepOutcome:
    return StepOutcome(
        RejectedState(tuple(sorted(set(reasons)))),
        True,
        "reject",
    )


def step(state: MachineState) -> StepOutcome:
    """Take one deterministic type-level control step."""

    if isinstance(state, (DoneState, RejectedState)):
        return StepOutcome(state, False, "terminal")

    if isinstance(state, StubState):
        built = build_machine_context(state.spec)
        if not built.ok or built.context is None:
            return _reject(*built.reasons)

        context = built.context
        if built.bypass:
            if not context.caller_accepts(
                context.entry_target_arm.result,
            ):
                return _reject(
                    "MACHINE_FINAL_BYPASS_RESULT_OUTSIDE_CALLER"
                )
            return StepOutcome(
                TargetState(
                    context=context,
                    remaining=(),
                    target_arm=context.entry_target_arm,
                    return_to_caller=True,
                ),
                True,
                "final_bypass",
            )

        return StepOutcome(
            HandlerState(
                context=context,
                remaining=context.spec.program.instructions,
            ),
            True,
            "interception_enter",
        )

    if isinstance(state, StackHandoffState):
        built = build_stack_handoff(
            state.outer_context,
            state.inner_spec,
        )
        if not built.ok or built.context is None:
            return _reject(*built.reasons)

        context = built.context
        if built.bypass:
            if not context.caller_accepts(
                context.entry_target_arm.result,
            ):
                return _reject(
                    "STACK_FINAL_BYPASS_RESULT_OUTSIDE_CALLER"
                )
            return StepOutcome(
                TargetState(
                    context=context,
                    remaining=(),
                    target_arm=context.entry_target_arm,
                    return_to_caller=True,
                ),
                True,
                "stack_final_bypass",
            )

        return StepOutcome(
            HandlerState(
                context=context,
                remaining=context.spec.program.instructions,
            ),
            True,
            "stack_interception_enter",
        )

    if isinstance(state, TargetState):
        if state.return_to_caller:
            return StepOutcome(
                DoneState(
                    state.context,
                    state.target_arm.result,
                    bypassed=True,
                ),
                True,
                "target_return_to_caller",
            )
        return StepOutcome(
            HandlerState(
                state.context,
                state.remaining,
                last_target_result=state.target_arm.result,
            ),
            True,
            "target_return_to_handler",
        )

    if not isinstance(state, HandlerState):
        return _reject("MACHINE_UNKNOWN_STATE")

    if not state.remaining:
        return _reject("HANDLER_FELL_THROUGH")

    instruction = state.remaining[0]
    rest = state.remaining[1:]
    context = state.context
    graph = context.spec.source_world.graph

    if isinstance(instruction, ReturnType):
        if not graph.is_subtype(
            instruction.result_type,
            context.handler_result_bound,
        ):
            return _reject("HANDLER_RESULT_EXCEEDS_ARM_BOUND")
        if not context.caller_accepts(instruction.result_type):
            return _reject("HANDLER_RESULT_EXCEEDS_CALLER_BOUND")
        return StepOutcome(
            DoneState(context, instruction.result_type),
            True,
            "handler_return",
        )

    if isinstance(instruction, ReturnLast):
        if state.last_target_result is None:
            return _reject("HANDLER_LAST_RESULT_UNAVAILABLE")
        if not graph.is_subtype(
            state.last_target_result,
            context.handler_result_bound,
        ):
            return _reject("HANDLER_LAST_RESULT_EXCEEDS_BOUND")
        if not context.caller_accepts(
            state.last_target_result,
        ):
            return _reject("HANDLER_LAST_RESULT_EXCEEDS_CALLER")
        return StepOutcome(
            DoneState(
                context,
                state.last_target_result,
            ),
            True,
            "handler_return_last",
        )

    if isinstance(instruction, Proceed):
        selected = proceed_reselect(
            context.spec.target_world,
            context.invocation,
            target_receiver=context.spec.target_receiver,
            arguments=instruction.arguments,
        )
        if not selected.ok or selected.target_arm is None:
            return _reject(*selected.reasons)
        return StepOutcome(
            TargetState(
                context=context,
                remaining=rest,
                target_arm=selected.target_arm,
                return_to_caller=False,
                last_before_proceed=state.last_target_result,
            ),
            True,
            "proceed_select",
        )

    return _reject("HANDLER_UNKNOWN_INSTRUCTION")


def start_stack(
    specs: tuple[MachineSpec, ...],
) -> StackMachineState:
    """Create an arbitrary-depth same-surface stack execution.

    Layer 0 is the caller-visible outer proxy. A Proceed at layer i enters
    layer i+1 while one remains; the deepest layer's Proceed reaches its normal
    target. This driver is authored for later probes and has not been run.
    """

    if not specs:
        raise ValueError("stack execution needs at least one layer")
    return StackMachineState(
        specs=specs,
        depth=0,
        active=StubState(specs[0]),
    )


def stack_state_invariant(
    state: StackMachineState,
) -> bool:
    if not state.specs:
        return False
    if state.depth < 0 or state.depth >= len(state.specs):
        return False
    if not state_invariant(state.active):
        return False
    if any(
        continuation.depth < 0
        or continuation.depth >= state.depth
        or not continuation.context.invariant()
        for continuation in state.continuations
    ):
        return False
    if tuple(
        continuation.depth
        for continuation in state.continuations
    ) != tuple(
        sorted(
            continuation.depth
            for continuation in state.continuations
        )
    ):
        return False
    return True


def _enter_next_stack_layer(
    state: StackMachineState,
    handler: HandlerState,
    instruction: Proceed,
) -> StackStepOutcome:
    next_depth = state.depth + 1
    if next_depth >= len(state.specs):
        raise ValueError("no next stack layer")

    next_spec = state.specs[next_depth]
    expected_arguments = (
        handler.context.spec.exact_call.arguments
        if instruction.arguments is None
        else instruction.arguments
    )

    reasons: list[str] = []
    if (
        next_spec.exact_call.receiver
        != handler.context.spec.target_receiver
    ):
        reasons.append("STACK_EXACT_RECEIVER_NOT_OUTER_TARGET")
    if (
        next_spec.exact_call.selector
        != handler.context.invocation.arm.selector
    ):
        reasons.append("STACK_EXACT_SELECTOR_NOT_OUTER_ARM")
    if (
        next_spec.exact_call.generic
        != handler.context.invocation.arm.generic
    ):
        reasons.append("STACK_EXACT_GENERIC_NOT_OUTER_ARM")
    if next_spec.exact_call.arguments != expected_arguments:
        reasons.append("STACK_EXACT_ARGUMENTS_NOT_PROCEED_ARGUMENTS")

    if reasons:
        return StackStepOutcome(
            StackMachineState(
                state.specs,
                state.depth,
                RejectedState(tuple(sorted(set(reasons)))),
                state.continuations,
            ),
            True,
            "stack_reject",
        )

    built = build_stack_handoff(
        handler.context,
        next_spec,
    )
    if not built.ok or built.context is None:
        return StackStepOutcome(
            StackMachineState(
                state.specs,
                state.depth,
                RejectedState(built.reasons),
                state.continuations,
            ),
            True,
            "stack_reject",
        )

    continuation = StackContinuation(
        depth=state.depth,
        context=handler.context,
        remaining=handler.remaining[1:],
        last_before_proceed=handler.last_target_result,
    )
    continuations = state.continuations + (continuation,)
    inner_context = built.context

    if built.bypass:
        if not inner_context.caller_accepts(
            inner_context.entry_target_arm.result,
        ):
            active: MachineState = RejectedState(
                ("STACK_FINAL_BYPASS_RESULT_OUTSIDE_CALLER",)
            )
            event = "stack_reject"
        else:
            active = TargetState(
                context=inner_context,
                remaining=(),
                target_arm=inner_context.entry_target_arm,
                return_to_caller=True,
            )
            event = "stack_final_bypass"
    else:
        active = HandlerState(
            context=inner_context,
            remaining=inner_context.spec.program.instructions,
        )
        event = "stack_interception_enter"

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


def stack_step(
    state: StackMachineState,
) -> StackStepOutcome:
    """Take one step of nested same-surface interception.

    The only stack-specific rules are:
      * Proceed enters the next proxy layer while one remains; and
      * an inner Done result resumes the suspended outer handler.

    All intra-layer transitions continue to use step().
    """

    active = state.active

    if isinstance(active, RejectedState):
        return StackStepOutcome(state, False, "terminal")

    if isinstance(active, DoneState):
        if not state.continuations:
            return StackStepOutcome(state, False, "terminal")

        continuation = state.continuations[-1]
        graph = continuation.context.spec.source_world.graph
        if not graph.is_subtype(
            active.result_type,
            continuation.context.invocation.arm.result,
        ):
            rejected = StackMachineState(
                state.specs,
                continuation.depth,
                RejectedState(
                    ("STACK_RETURN_WIDENS_OUTER_ARM",)
                ),
                state.continuations[:-1],
            )
            return StackStepOutcome(
                rejected,
                True,
                "stack_reject",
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
            "stack_return_to_outer_handler",
        )

    if (
        isinstance(active, HandlerState)
        and active.remaining
        and isinstance(active.remaining[0], Proceed)
        and state.depth + 1 < len(state.specs)
    ):
        return _enter_next_stack_layer(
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


@dataclass(frozen=True)
class StackMachineRun:
    terminal: StackMachineState
    events: tuple[str, ...]
    invariant_holds: bool
    steps: int


def run_stack_to_terminal(
    specs: tuple[MachineSpec, ...],
    *,
    max_steps: int = 256,
) -> StackMachineRun:
    """Convenience driver for future arbitrary-depth stack probes.

    Authored only; no stack execution was performed in this workstream.
    """

    state = start_stack(specs)
    events: list[str] = []
    invariant_holds = stack_state_invariant(state)

    for index in range(max_steps):
        outcome = stack_step(state)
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
            and stack_state_invariant(state)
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
        terminal=state,
        events=tuple(events),
        invariant_holds=False,
        steps=max_steps,
    )


@dataclass(frozen=True)
class MachineRun:
    terminal: MachineState
    events: tuple[str, ...]
    invariant_holds: bool
    steps: int


def run_to_terminal(
    spec: MachineSpec,
    *,
    max_steps: int = 64,
) -> MachineRun:
    """Convenience driver for later probes.

    This function is authored for future execution. Adding it does not imply
    that any machine run was performed in this workstream.
    """

    state: MachineState = StubState(spec)
    events: list[str] = []
    invariant_holds = state_invariant(state)

    for index in range(max_steps):
        outcome = step(state)
        if not outcome.advanced:
            return MachineRun(
                terminal=state,
                events=tuple(events),
                invariant_holds=invariant_holds,
                steps=index,
            )
        state = outcome.state
        events.append(outcome.event)
        invariant_holds = (
            invariant_holds
            and state_invariant(state)
        )
        if isinstance(state, (DoneState, RejectedState)):
            return MachineRun(
                terminal=state,
                events=tuple(events),
                invariant_holds=invariant_holds,
                steps=index + 1,
            )

    return MachineRun(
        terminal=RejectedState(("MACHINE_STEP_LIMIT",)),
        events=tuple(events),
        invariant_holds=False,
        steps=max_steps,
    )
