"""Fixed-world small-step mediation machine for typed interception (P3).

Executable reference model of ``formal/TypedInterceptionMachine.v`` (ratified
dispatch suite, 2026-11-16).  It is type-level: a finite HandlerProgram exposes
only the control decisions relevant to the metatheory:

* ``ReturnType(r)``  return a handler-constructed value of exact type ``r``;
* ``Proceed(args)``  issue a fresh target send under the *source* arm contract
  (XFORM-PROCEED-SOURCE), optionally with replacement exact arguments; and
* ``ReturnLast()``   return the most recent target result unchanged.

One mediation event carries three call keys, as in the mechanized
``MediationEvent``:

* ``site``     the caller's call key on the exposed surface;
* ``exposed``  the arm selected in the admitted exposed route set (the
               handler result bound);
* ``source``   the declared source arm Proceed retains.  For plain
               interception it equals ``exposed``; for a transforming proxy it
               is ``ExposedArm::Source`` from MappedArmOf provenance.

Control states mirror the Coq ``Control`` type: Stub, Handler, Target,
Returned, Delivered, BoundaryRejected.  There is no finality input and no
direct-target path (FINAL-INHERITANCE-ONLY, PROXY-FINAL-MEDIATED): every stub
entry runs the handler.  There is no Rekey step (XFORM-NO-REKEY).  Steps carry
no static checks; handler typing is a separate judgment (``ProgramWellTyped``)
applied at construction.  The only runtime test is the outer checked-site
boundary.

All route selection is delegated to the shared dispatch model through
``interception.construct_invocation``/``construct_transformation`` and
``interception.proceed_select``.  There is no second selector in this file.

``MachineRules`` parameterizes the typing and delivery rules so that the
mutation controls mirroring the Coq run record (``mutation-controls.log``) can
be stated against the same reference invariant.  ``RATIFIED_RULES`` is the
ratified semantics; every other rule set is a mutant.
"""

from __future__ import annotations

from collections import deque
from dataclasses import dataclass
from enum import Enum
from itertools import product
from typing import Iterator, TypeAlias

from .core import CallCert, DispatchKey, DispatchWorld, TypeId
from .interception import (
    ArmKey,
    ArmTransform,
    FinalityIndex,
    SiteKey,
    SiteMode,
    TransformedSurface,
    construct_invocation,
    construct_transformation,
    derive_transformed_surface,
    mapped_arm_shape_holds,
    proceed_select,
    site_from_arm,
    source_arm_runtime_domain,
    target_proof_for_source_arm,
)


# ---------------------------------------------------------------------------
# Handler programs
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class ReturnType:
    result_type: TypeId


@dataclass(frozen=True)
class Proceed:
    """Fresh target send under the source arm contract.

    ``arguments=None`` forwards the caller's arguments; that is only typable
    when the argument map is the identity (no unconditional zero-argument
    ``proceed()`` exists under a non-identity FA).
    """

    arguments: tuple[TypeId, ...] | None = None


@dataclass(frozen=True)
class ReturnLast:
    pass


HandlerInstruction: TypeAlias = ReturnType | Proceed | ReturnLast


@dataclass(frozen=True)
class HandlerProgram:
    instructions: tuple[HandlerInstruction, ...]


IDENTITY_PROGRAM = HandlerProgram((Proceed(), ReturnLast()))


# ---------------------------------------------------------------------------
# Rule sets (ratified + mutation controls)
# ---------------------------------------------------------------------------

class HandlerBoundRule(Enum):
    """What bounds a handler return."""

    EXPOSED_ARM = "exposed_arm"
    """Ratified: ExposedArm.Result = FR(Source.Result) (INT-RETURN-ARM)."""

    SITE_ONLY = "site_only"
    """Mutant (TI-N1): the caller Site result, i.e. FR applied to the source
    caller Site for the canonical result-only fixture."""


class ContinuationRule(Enum):
    """At which type a Proceed result is statically known to the handler."""

    SOURCE_ARM = "source_arm"
    """Ratified: proceed -> ExposedArm::Source::Result."""

    EXPOSED_ARM = "exposed_arm"
    """Mutant: the continuation is typed at ExposedArm.Result."""


@dataclass(frozen=True)
class MachineRules:
    handler_bound: HandlerBoundRule = HandlerBoundRule.EXPOSED_ARM
    continuation: ContinuationRule = ContinuationRule.SOURCE_ARM
    checked_delivery_tests_site: bool = True
    """False is a mutant: checked sites are delivered like proven sites."""
    proven_site_requires_result_fact: bool = True
    """False is a mutant: proven events are built without establishing
    Exposed.Result <: Site.Result."""


RATIFIED_RULES = MachineRules()


# ---------------------------------------------------------------------------
# Specifications and mediation events
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class MachineSpec:
    """One stub entry: caller site, exact call, proxy surfaces, handler.

    ``source_world`` is the proxy's source surface S; ``target_world`` is the
    hidden target's surface used for Proceed.  ``transform`` is ``(FA, FR)``
    for a transforming proxy (``None`` for plain interception); the caller
    site and exact call are then on the exposed transformed surface.
    ``finality`` is declaration metadata only: no rule reads it.
    """

    source_world: DispatchWorld
    target_world: DispatchWorld
    site_cert: CallCert
    exact_call: DispatchKey
    target_receiver: TypeId
    program: HandlerProgram
    site_mode: SiteMode = SiteMode.PROVEN
    transform: ArmTransform | None = None
    finality: FinalityIndex = FinalityIndex()


@dataclass(frozen=True)
class MediationEvent:
    spec: MachineSpec
    mode: SiteMode
    site: SiteKey
    exposed: ArmKey
    source: ArmKey
    exact_call: DispatchKey
    surface: TransformedSurface | None = None

    @property
    def graph(self):
        return self.spec.source_world.graph

    @property
    def plain(self) -> bool:
        return self.surface is None

    @property
    def exposed_world(self) -> DispatchWorld:
        if self.surface is None:
            return self.spec.source_world
        return self.surface.exposed_world

    def proceed_arguments(
        self,
        instruction: Proceed,
    ) -> tuple[TypeId, ...] | None:
        if instruction.arguments is not None:
            return instruction.arguments
        if self.surface is None or self.surface.transform.identity_arguments:
            return self.exact_call.arguments
        return None


@dataclass(frozen=True)
class EventConstruction:
    ok: bool
    event: MediationEvent | None = None
    reasons: tuple[str, ...] = ()


def build_event(
    spec: MachineSpec,
    rules: MachineRules = RATIFIED_RULES,
) -> EventConstruction:
    """Construct the mediation event for one stub entry.

    Plain interception selects in the source route set.  A transforming proxy
    derives its admitted exposed route set, selects there, and takes the
    source arm from MappedArmOf provenance; it never preselects a source arm
    and never computes a Rekey.  PROXY-TARGET-PROOF discharges target
    availability for the source arm.
    """

    reasons: list[str] = []
    if spec.source_world.graph != spec.target_world.graph:
        reasons.append("MACHINE_TYPE_UNIVERSE_MISMATCH")
    if (
        spec.source_world.generic_descriptors
        != spec.target_world.generic_descriptors
    ):
        reasons.append("MACHINE_GENERIC_UNIVERSE_MISMATCH")
    if reasons:
        return EventConstruction(False, None, tuple(sorted(set(reasons))))

    construction_mode = spec.site_mode
    if (
        spec.site_mode is SiteMode.PROVEN
        and not rules.proven_site_requires_result_fact
    ):
        construction_mode = SiteMode.CHECKED

    surface: TransformedSurface | None = None
    if spec.transform is None:
        built = construct_invocation(
            spec.source_world,
            spec.site_cert,
            spec.exact_call,
            construction_mode,
        )
        if not built.ok or built.evidence is None:
            return EventConstruction(False, None, built.reasons)
        site = built.evidence.site
        exposed = source = built.evidence.arm
    else:
        derived = derive_transformed_surface(
            spec.source_world,
            spec.transform,
        )
        if not derived.ok or derived.surface is None:
            return EventConstruction(False, None, derived.reasons)
        surface = derived.surface
        transformed = construct_transformation(
            surface,
            spec.site_cert,
            spec.exact_call,
            construction_mode,
        )
        if not transformed.ok or transformed.evidence is None:
            return EventConstruction(False, None, transformed.reasons)
        site = transformed.evidence.site
        exposed = transformed.evidence.exposed
        source = transformed.evidence.source

    target_failures = target_proof_for_source_arm(
        spec.target_world,
        source,
        target_receiver=spec.target_receiver,
    )
    if target_failures:
        return EventConstruction(
            False,
            None,
            tuple(
                "MACHINE_TARGET_PROOF_FAILED:" + reason
                for reason in target_failures
            ),
        )

    return EventConstruction(
        True,
        MediationEvent(
            spec=spec,
            mode=spec.site_mode,
            site=site,
            exposed=exposed,
            source=source,
            exact_call=spec.exact_call,
            surface=surface,
        ),
    )


def event_well_formed(event: MediationEvent) -> tuple[str, ...]:
    """The fields of the mechanized ``MediationEvent`` record; returns failures."""

    graph = event.graph
    failures: list[str] = []
    if (
        event.site.selector != event.exposed.selector
        or event.site.generic != event.exposed.generic
    ):
        failures.append("EVENT_SITE_EXPOSED_KEY_MISMATCH")
    if (
        event.exposed.selector != event.source.selector
        or event.exposed.generic != event.source.generic
    ):
        failures.append("EVENT_EXPOSED_SOURCE_KEY_MISMATCH")
    if event.mode is SiteMode.PROVEN and not graph.is_subtype(
        event.exposed.result,
        event.site.result,
    ):
        failures.append("EVENT_PROVEN_RESULT_FACT_MISSING")
    if event.surface is None:
        if event.exposed != event.source:
            failures.append("EVENT_PLAIN_EXPOSED_IS_NOT_SOURCE")
    elif not mapped_arm_shape_holds(
        event.surface.transform,
        event.source,
        event.exposed,
    ):
        failures.append("EVENT_MAPPED_ARM_SHAPE_MISSING")
    if target_proof_for_source_arm(
        event.spec.target_world,
        event.source,
        target_receiver=event.spec.target_receiver,
    ):
        failures.append("EVENT_TARGET_UNAVAILABLE")
    return tuple(failures)


# ---------------------------------------------------------------------------
# Handler typing (ProgramWellTyped)
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class TypingResult:
    ok: bool
    reasons: tuple[str, ...] = ()


def handler_result_bound(
    event: MediationEvent,
    rules: MachineRules = RATIFIED_RULES,
) -> TypeId:
    if rules.handler_bound is HandlerBoundRule.EXPOSED_ARM:
        return event.exposed.result
    return event.site.result


def continuation_result(
    event: MediationEvent,
    rules: MachineRules = RATIFIED_RULES,
) -> TypeId:
    if rules.continuation is ContinuationRule.SOURCE_ARM:
        return event.source.result
    return event.exposed.result


def _typing_failure(reason: str) -> TypingResult:
    return TypingResult(False, (reason,))


def program_well_typed(
    event: MediationEvent,
    last: TypeId | None,
    instructions: tuple[HandlerInstruction, ...],
    rules: MachineRules = RATIFIED_RULES,
) -> TypingResult:
    """``ProgramWellTyped event last instructions`` of the mechanized machine.

    Every returned value is bounded by the selected exposed arm; a Proceed
    result is statically typed at the source arm result.  Proceed arguments,
    which the Coq instruction leaves implicit, must be exact runtime types
    inside the source arm (``proceed(with: ExposedArm::Source::Arguments)``).
    """

    graph = event.graph
    if not instructions:
        return _typing_failure("HANDLER_PROGRAM_EMPTY")
    head, rest = instructions[0], instructions[1:]
    bound = handler_result_bound(event, rules)

    if isinstance(head, ReturnType):
        if rest:
            return _typing_failure("HANDLER_DEAD_CODE_AFTER_RETURN")
        if head.result_type not in graph.types:
            return _typing_failure("HANDLER_RETURN_TYPE_UNKNOWN")
        if not graph.is_subtype(head.result_type, bound):
            return _typing_failure("HANDLER_RETURN_EXCEEDS_HANDLER_BOUND")
        return TypingResult(True)

    if isinstance(head, ReturnLast):
        if rest:
            return _typing_failure("HANDLER_DEAD_CODE_AFTER_RETURN")
        if last is None:
            return _typing_failure("HANDLER_RETURN_LAST_WITHOUT_PROCEED")
        if not graph.is_subtype(last, bound):
            return _typing_failure("HANDLER_RETURN_LAST_EXCEEDS_HANDLER_BOUND")
        return TypingResult(True)

    if isinstance(head, Proceed):
        arguments = event.proceed_arguments(head)
        if arguments is None:
            return _typing_failure("HANDLER_PROCEED_NEEDS_SOURCE_ARGUMENTS")
        if not graph.vector_leq(arguments, event.source.arguments):
            return _typing_failure(
                "HANDLER_PROCEED_ARGUMENTS_OUTSIDE_SOURCE_ARM"
            )
        if any(item not in graph.runtime_types for item in arguments):
            return _typing_failure("HANDLER_PROCEED_ARGUMENTS_NOT_EXACT")
        return program_well_typed(
            event,
            continuation_result(event, rules),
            rest,
            rules,
        )

    return _typing_failure("HANDLER_UNKNOWN_INSTRUCTION")


# ---------------------------------------------------------------------------
# Control states
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class StubState:
    event: MediationEvent
    program: tuple[HandlerInstruction, ...]


@dataclass(frozen=True)
class HandlerState:
    event: MediationEvent
    remaining: tuple[HandlerInstruction, ...]
    last: TypeId | None = None


@dataclass(frozen=True)
class TargetState:
    event: MediationEvent
    remaining: tuple[HandlerInstruction, ...]
    target: ArmKey
    target_call: DispatchKey


@dataclass(frozen=True)
class ReturnedState:
    event: MediationEvent
    result: TypeId


@dataclass(frozen=True)
class DeliveredState:
    event: MediationEvent
    result: TypeId


@dataclass(frozen=True)
class BoundaryRejectedState:
    event: MediationEvent
    result: TypeId


MachineState: TypeAlias = (
    StubState
    | HandlerState
    | TargetState
    | ReturnedState
    | DeliveredState
    | BoundaryRejectedState
)


def terminal(state: MachineState) -> bool:
    return isinstance(state, (DeliveredState, BoundaryRejectedState))


def control_measure(state: MachineState) -> int:
    """``control_measure`` of the mechanized machine (strictly decreasing)."""

    if isinstance(state, StubState):
        return 2 * len(state.program) + 3
    if isinstance(state, HandlerState):
        return 2 * len(state.remaining) + 2
    if isinstance(state, TargetState):
        return 2 * len(state.remaining) + 3
    if isinstance(state, ReturnedState):
        return 1
    return 0


# ---------------------------------------------------------------------------
# Steps
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class StepOutcome:
    state: MachineState
    advanced: bool
    event: str


def _stuck(state: MachineState, reason: str) -> tuple[StepOutcome, ...]:
    return (StepOutcome(state, False, "stuck:" + reason),)


def successors(
    state: MachineState,
    rules: MachineRules = RATIFIED_RULES,
) -> tuple[StepOutcome, ...]:
    """All one-step successors (``Step`` is nondeterministic only in the
    exact type a target returns, which may be any subtype of the selected
    target arm result)."""

    if terminal(state):
        return (StepOutcome(state, False, "terminal"),)

    if isinstance(state, StubState):
        return (
            StepOutcome(
                HandlerState(state.event, state.program, None),
                True,
                "interception_enter",
            ),
        )

    event = state.event
    graph = event.graph

    if isinstance(state, HandlerState):
        if not state.remaining:
            return _stuck(state, "HANDLER_FELL_THROUGH")
        head, rest = state.remaining[0], state.remaining[1:]
        if isinstance(head, ReturnType):
            if rest:
                return _stuck(state, "HANDLER_DEAD_CODE")
            return (
                StepOutcome(
                    ReturnedState(event, head.result_type),
                    True,
                    "handler_return",
                ),
            )
        if isinstance(head, ReturnLast):
            if rest:
                return _stuck(state, "HANDLER_DEAD_CODE")
            if state.last is None:
                return _stuck(state, "HANDLER_LAST_RESULT_UNAVAILABLE")
            return (
                StepOutcome(
                    ReturnedState(event, state.last),
                    True,
                    "handler_return_last",
                ),
            )
        if isinstance(head, Proceed):
            arguments = event.proceed_arguments(head)
            if arguments is None:
                return _stuck(state, "PROCEED_ARGUMENTS_UNAVAILABLE")
            selected = proceed_select(
                event.spec.target_world,
                event.source,
                target_receiver=event.spec.target_receiver,
                arguments=arguments,
            )
            if (
                not selected.ok
                or selected.target_arm is None
                or selected.target_call is None
            ):
                return _stuck(state, ",".join(selected.reasons))
            return (
                StepOutcome(
                    TargetState(
                        event,
                        rest,
                        selected.target_arm,
                        selected.target_call,
                    ),
                    True,
                    "proceed_select",
                ),
            )
        return _stuck(state, "HANDLER_UNKNOWN_INSTRUCTION")

    if isinstance(state, TargetState):
        return tuple(
            StepOutcome(
                HandlerState(event, state.remaining, result),
                True,
                "target_return",
            )
            for result in graph.types
            if graph.is_subtype(result, state.target.result)
        )

    if isinstance(state, ReturnedState):
        if event.mode is SiteMode.PROVEN:
            return (
                StepOutcome(
                    DeliveredState(event, state.result),
                    True,
                    "deliver_proven",
                ),
            )
        if not rules.checked_delivery_tests_site:
            return (
                StepOutcome(
                    DeliveredState(event, state.result),
                    True,
                    "deliver_unchecked",
                ),
            )
        if graph.is_subtype(state.result, event.site.result):
            return (
                StepOutcome(
                    DeliveredState(event, state.result),
                    True,
                    "deliver_checked",
                ),
            )
        return (
            StepOutcome(
                BoundaryRejectedState(event, state.result),
                True,
                "boundary_reject",
            ),
        )

    raise TypeError(f"unknown machine state {state!r}")


def step(
    state: MachineState,
    rules: MachineRules = RATIFIED_RULES,
) -> StepOutcome:
    """Deterministic step: a target returns exactly its declared result type
    (the reflexivity witness used by ``fixed_machine_progress``)."""

    outcomes = successors(state, rules)
    if isinstance(state, TargetState):
        for outcome in outcomes:
            assert isinstance(outcome.state, HandlerState)
            if outcome.state.last == state.target.result:
                return outcome
    return outcomes[0]


# ---------------------------------------------------------------------------
# Reference invariant (WellTypedControl)
# ---------------------------------------------------------------------------

def _target_refines_source(event: MediationEvent, target: ArmKey) -> bool:
    graph = event.graph
    return (
        target.selector == event.source.selector
        and target.generic == event.source.generic
        and graph.vector_leq(target.arguments, event.source.arguments)
        and graph.is_subtype(target.result, event.source.result)
    )


def well_typed_control(
    state: MachineState,
    rules: MachineRules = RATIFIED_RULES,
) -> bool:
    """``WellTypedControl`` of the mechanized machine.

    Stub/Handler/Target typing uses the (possibly mutated) handler typing of
    ``rules``; the Returned/Delivered/BoundaryRejected conditions are fixed:
    a returned value is inside the selected exposed arm, a delivered value is
    inside both the exposed arm and the caller Site, and a rejection happens
    only at a checked site for a value inside the exposed arm.
    """

    graph = state.event.graph
    event = state.event
    if isinstance(state, StubState):
        return program_well_typed(event, None, state.program, rules).ok
    if isinstance(state, HandlerState):
        return program_well_typed(
            event,
            state.last,
            state.remaining,
            rules,
        ).ok
    if isinstance(state, TargetState):
        return _target_refines_source(event, state.target) and (
            program_well_typed(
                event,
                continuation_result(event, rules),
                state.remaining,
                rules,
            ).ok
        )
    if isinstance(state, ReturnedState):
        return graph.is_subtype(state.result, event.exposed.result)
    if isinstance(state, DeliveredState):
        return graph.is_subtype(
            state.result,
            event.exposed.result,
        ) and graph.is_subtype(state.result, event.site.result)
    if isinstance(state, BoundaryRejectedState):
        return (
            event.mode is SiteMode.CHECKED
            and graph.is_subtype(state.result, event.exposed.result)
            and not graph.is_subtype(state.result, event.site.result)
        )
    return False


# ---------------------------------------------------------------------------
# Runs
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class MachineRun:
    event: MediationEvent | None
    terminal: MachineState | None
    events: tuple[str, ...]
    invariant_holds: bool
    steps: int
    refused: tuple[str, ...] = ()

    @property
    def delivered(self) -> DeliveredState | None:
        if isinstance(self.terminal, DeliveredState):
            return self.terminal
        return None

    @property
    def mediated(self) -> bool:
        """PROXY-FINAL-MEDIATED: the run entered the handler at stub entry."""

        return bool(self.events) and self.events[0] == "interception_enter"


def run_event(
    event: MediationEvent,
    program: HandlerProgram,
    rules: MachineRules = RATIFIED_RULES,
    *,
    max_steps: int = 64,
) -> MachineRun:
    """Run one event deterministically without consulting handler typing.

    Mirrors the machine's untyped ``Step`` relation: an ill-typed program can
    be run to observe what an unchecked VM would deliver.
    """

    state: MachineState = StubState(event, program.instructions)
    names: list[str] = []
    invariant = well_typed_control(state, rules)
    for index in range(max_steps):
        outcome = step(state, rules)
        if not outcome.advanced:
            if outcome.event != "terminal":
                names.append(outcome.event)
            return MachineRun(
                event,
                state,
                tuple(names),
                invariant and terminal(state),
                index,
            )
        state = outcome.state
        names.append(outcome.event)
        invariant = invariant and well_typed_control(state, rules)
    return MachineRun(event, state, tuple(names), False, max_steps)


def run_to_terminal(
    spec: MachineSpec,
    rules: MachineRules = RATIFIED_RULES,
    *,
    max_steps: int = 64,
) -> MachineRun:
    """Construct the event, type the handler, and run it.

    Construction failures and handler typing failures are static refusals
    (``refused``); they are not machine states.
    """

    built = build_event(spec, rules)
    if not built.ok or built.event is None:
        return MachineRun(None, None, (), False, 0, built.reasons)
    typing = program_well_typed(
        built.event,
        None,
        spec.program.instructions,
        rules,
    )
    if not typing.ok:
        return MachineRun(built.event, None, (), False, 0, typing.reasons)
    return run_event(built.event, spec.program, rules, max_steps=max_steps)


# ---------------------------------------------------------------------------
# Exhaustive checking (model analogues of the mechanized theorems)
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class Violation:
    kind: str
    state: MachineState
    detail: str = ""


@dataclass(frozen=True)
class MediationCheck:
    states: int
    transitions: int
    terminals: tuple[MachineState, ...]
    violations: tuple[Violation, ...]

    @property
    def ok(self) -> bool:
        return not self.violations


def explore(
    event: MediationEvent,
    program: HandlerProgram,
    rules: MachineRules = RATIFIED_RULES,
    *,
    max_states: int = 100_000,
) -> MediationCheck:
    """Explore every reachable control state of one well-typed stub.

    Checks, over all nondeterministic target returns: preservation of
    ``well_typed_control`` (TI-P4), progress of every non-terminal state
    (TI-P5), strict decrease of ``control_measure`` (termination), and the
    terminal properties ``delivered_result_within_site_and_arm`` /
    ``boundary_rejection_is_checked_and_within_arm``.
    """

    start = StubState(event, program.instructions)
    violations: list[Violation] = []
    if not well_typed_control(start, rules):
        violations.append(Violation("PRECONDITION_STUB_ILL_TYPED", start))
        return MediationCheck(1, 0, (), tuple(violations))

    seen: set[MachineState] = {start}
    queue: deque[MachineState] = deque((start,))
    terminals: list[MachineState] = []
    transitions = 0
    while queue:
        if len(seen) > max_states:
            violations.append(Violation("STATE_LIMIT", start))
            break
        state = queue.popleft()
        outcomes = successors(state, rules)
        if terminal(state):
            terminals.append(state)
            if not well_typed_control(state, rules):
                violations.append(Violation("TERMINAL_ILL_TYPED", state))
            continue
        for outcome in outcomes:
            if not outcome.advanced:
                violations.append(
                    Violation("PROGRESS", state, outcome.event)
                )
                continue
            transitions += 1
            after = outcome.state
            if not well_typed_control(after, rules):
                violations.append(
                    Violation("PRESERVATION", after, outcome.event)
                )
            if control_measure(after) >= control_measure(state):
                violations.append(
                    Violation("MEASURE", after, outcome.event)
                )
            if after not in seen:
                seen.add(after)
                queue.append(after)
    return MediationCheck(
        len(seen),
        transitions,
        tuple(terminals),
        tuple(violations),
    )


def reachable_returned_results(
    event: MediationEvent,
    program: HandlerProgram,
    rules: MachineRules = RATIFIED_RULES,
) -> frozenset[TypeId]:
    """Every r with Stub ->* Returned(r) (observation level of TI-P7)."""

    start: MachineState = StubState(event, program.instructions)
    seen: set[MachineState] = {start}
    queue: deque[MachineState] = deque((start,))
    results: set[TypeId] = set()
    while queue:
        state = queue.popleft()
        if isinstance(state, ReturnedState):
            results.add(state.result)
            continue
        for outcome in successors(state, rules):
            if outcome.advanced and outcome.state not in seen:
                seen.add(outcome.state)
                queue.append(outcome.state)
    return frozenset(results)


def direct_target_results(
    event: MediationEvent,
    arguments: tuple[TypeId, ...] | None = None,
) -> frozenset[TypeId]:
    """``DirectTargetResult``: results of the unmediated target send."""

    actual = (
        event.proceed_arguments(Proceed())
        if arguments is None
        else arguments
    )
    if actual is None:
        return frozenset()
    selected = proceed_select(
        event.spec.target_world,
        event.source,
        target_receiver=event.spec.target_receiver,
        arguments=actual,
    )
    if not selected.ok or selected.target_arm is None:
        return frozenset()
    graph = event.graph
    return frozenset(
        result
        for result in graph.types
        if graph.is_subtype(result, selected.target_arm.result)
    )


def instruction_alphabet(
    event: MediationEvent,
) -> tuple[tuple[Proceed, ...], tuple[HandlerInstruction, ...]]:
    """Proceed choices and terminal instructions for program enumeration."""

    graph = event.graph
    proceeds = (Proceed(),) + tuple(
        Proceed(arguments)
        for arguments in source_arm_runtime_domain(graph, event.source)
    )
    finals: tuple[HandlerInstruction, ...] = tuple(
        ReturnType(result) for result in graph.types
    ) + (ReturnLast(),)
    return proceeds, finals


def enumerate_programs(
    event: MediationEvent,
    max_length: int = 3,
) -> Iterator[HandlerProgram]:
    """Every ``Proceed^k ; (Return r | ReturnLast)`` with ``k < max_length``."""

    proceeds, finals = instruction_alphabet(event)
    for count in range(max_length):
        for prefix in product(proceeds, repeat=count):
            for final in finals:
                yield HandlerProgram(tuple(prefix) + (final,))


@dataclass(frozen=True)
class SweepFinding:
    label: str
    program: HandlerProgram
    violation: Violation


@dataclass(frozen=True)
class SweepReport:
    events: int
    programs: int
    admitted: int
    states: int
    transitions: int
    delivered: int
    rejected: int
    findings: tuple[SweepFinding, ...]

    @property
    def ok(self) -> bool:
        return not self.findings

    def kinds(self) -> frozenset[str]:
        return frozenset(finding.violation.kind for finding in self.findings)


def sweep(
    labeled_events: tuple[tuple[str, MediationEvent], ...],
    rules: MachineRules = RATIFIED_RULES,
    *,
    max_length: int = 3,
) -> SweepReport:
    """Explore every program admitted by ``rules`` for every event."""

    programs = admitted = states = transitions = delivered = rejected = 0
    findings: list[SweepFinding] = []
    for label, event in labeled_events:
        for program in enumerate_programs(event, max_length):
            programs += 1
            if not program_well_typed(
                event,
                None,
                program.instructions,
                rules,
            ).ok:
                continue
            admitted += 1
            checked = explore(event, program, rules)
            states += checked.states
            transitions += checked.transitions
            delivered += sum(
                isinstance(state, DeliveredState)
                for state in checked.terminals
            )
            rejected += sum(
                isinstance(state, BoundaryRejectedState)
                for state in checked.terminals
            )
            findings.extend(
                SweepFinding(label, program, violation)
                for violation in checked.violations
            )
    return SweepReport(
        events=len(labeled_events),
        programs=programs,
        admitted=admitted,
        states=states,
        transitions=transitions,
        delivered=delivered,
        rejected=rejected,
        findings=tuple(findings),
    )


# ---------------------------------------------------------------------------
# Stacked proxies (PROXY-STACK-*)
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class StackContinuation:
    """Suspended outer handler while a deeper proxy layer runs."""

    depth: int
    event: MediationEvent
    remaining: tuple[HandlerInstruction, ...]


@dataclass(frozen=True)
class StackMachineState:
    """Arbitrary-depth stack execution state.

    ``events[i]`` is the mediation event of layer ``i``; layer 0 is the
    caller-visible outer proxy.  ``active`` is always one of the six control
    states.
    """

    events: tuple[MediationEvent, ...]
    depth: int
    active: MachineState
    continuations: tuple[StackContinuation, ...] = ()


@dataclass(frozen=True)
class StackConstruction:
    ok: bool
    state: StackMachineState | None = None
    reasons: tuple[str, ...] = ()


def exposed_world_of_spec(spec: MachineSpec) -> DispatchWorld | None:
    """The surface a caller of this proxy sees (PROXY-STACK-MAPPED)."""

    if spec.transform is None:
        return spec.source_world
    derived = derive_transformed_surface(spec.source_world, spec.transform)
    return derived.surface.exposed_world if derived.surface else None


def stack_link_reasons(
    outer: MediationEvent,
    inner_spec: MachineSpec,
    *,
    allow_transform: bool,
) -> tuple[str, ...]:
    """Static link from an enclosing layer to the proxy its Proceed reaches.

    The inner Site is the enclosing retained *source* arm (PROXY-STACK-SITE,
    XFORM-PROCEED-SOURCE); the inner exact call is the enclosing Proceed's
    send; the outer target surface is the inner proxy's exposed surface
    (PROXY-STACK-MAPPED); and the inner site is proven, because the enclosing
    Proceed is typed at the source arm result (SOUND-PROCEED-RESELECT).
    """

    reasons: list[str] = []
    if not allow_transform and (
        outer.spec.transform is not None or inner_spec.transform is not None
    ):
        reasons.append("STACK_TRANSFORMED_HANDOFF_OUT_OF_SCOPE")
    if outer.spec.target_world != exposed_world_of_spec(inner_spec):
        reasons.append("STACK_TARGET_IS_NOT_INNER_EXPOSED_SURFACE")
    if inner_spec.site_mode is not SiteMode.PROVEN:
        reasons.append("STACK_INNER_SITE_NOT_PROVEN")

    source = outer.source
    cert = inner_spec.site_cert
    if cert.selector != source.selector:
        reasons.append("STACK_SELECTOR_NOT_OUTER_ARM")
    if cert.generic_descriptor != source.generic:
        reasons.append("STACK_GENERIC_NOT_OUTER_ARM")
    if cert.argument_bounds != source.arguments:
        reasons.append("STACK_ARGUMENTS_NOT_OUTER_ARM")
    if cert.result_bound != source.result:
        reasons.append("STACK_RESULT_NOT_OUTER_ARM")

    exact = inner_spec.exact_call
    if exact.receiver != outer.spec.target_receiver:
        reasons.append("STACK_EXACT_RECEIVER_NOT_OUTER_TARGET")
    if exact.selector != source.selector:
        reasons.append("STACK_EXACT_SELECTOR_NOT_OUTER_ARM")
    if exact.generic != source.generic:
        reasons.append("STACK_EXACT_GENERIC_NOT_OUTER_ARM")
    for instruction in outer.spec.program.instructions:
        if isinstance(instruction, Proceed) and (
            outer.proceed_arguments(instruction) != exact.arguments
        ):
            reasons.append("STACK_EXACT_ARGUMENTS_NOT_PROCEED_ARGUMENTS")
    return tuple(sorted(set(reasons)))


def build_stack_events(
    specs: tuple[MachineSpec, ...],
    rules: MachineRules = RATIFIED_RULES,
    *,
    allow_transform: bool = False,
) -> tuple[tuple[MediationEvent, ...], tuple[str, ...]]:
    """Build and type every layer; returns (events, refusal reasons)."""

    if not specs:
        return (), ("STACK_EMPTY",)
    events: list[MediationEvent] = []
    for depth, spec in enumerate(specs):
        if depth > 0:
            link = stack_link_reasons(
                events[-1],
                spec,
                allow_transform=allow_transform,
            )
            if link:
                return tuple(events), link
        built = build_event(spec, rules)
        if not built.ok or built.event is None:
            prefix = "STACK_INNER_" if depth > 0 else ""
            return tuple(events), tuple(
                prefix + reason for reason in built.reasons
            )
        typing = program_well_typed(
            built.event,
            None,
            spec.program.instructions,
            rules,
        )
        if not typing.ok:
            return tuple(events), tuple(
                f"STACK_LAYER_{depth}_" + reason for reason in typing.reasons
            )
        events.append(built.event)
    return tuple(events), ()


def start_stack(
    specs: tuple[MachineSpec, ...],
    rules: MachineRules = RATIFIED_RULES,
    *,
    allow_transform: bool = False,
) -> StackConstruction:
    events, reasons = build_stack_events(
        specs,
        rules,
        allow_transform=allow_transform,
    )
    if reasons:
        return StackConstruction(False, None, reasons)
    return StackConstruction(
        True,
        StackMachineState(
            events=events,
            depth=0,
            active=StubState(events[0], events[0].spec.program.instructions),
        ),
    )


def stack_state_invariant(
    state: StackMachineState,
    rules: MachineRules = RATIFIED_RULES,
) -> bool:
    """Every suspended handler is well typed at its retained source arm, the
    active control is well typed, and an inner delivery refines the enclosing
    source arm it resumes."""

    if not state.events or not 0 <= state.depth < len(state.events):
        return False
    if state.active.event != state.events[state.depth]:
        return False
    if not well_typed_control(state.active, rules):
        return False
    depths = tuple(item.depth for item in state.continuations)
    if depths != tuple(range(len(depths))) or len(depths) != state.depth:
        return False
    for continuation in state.continuations:
        if continuation.event != state.events[continuation.depth]:
            return False
        if not program_well_typed(
            continuation.event,
            continuation_result(continuation.event, rules),
            continuation.remaining,
            rules,
        ).ok:
            return False
    if state.continuations and isinstance(state.active, DeliveredState):
        enclosing = state.continuations[-1].event
        if not enclosing.graph.is_subtype(
            state.active.result,
            enclosing.source.result,
        ):
            return False
    return True


@dataclass(frozen=True)
class StackStepOutcome:
    state: StackMachineState
    advanced: bool
    event: str


def stack_step(
    state: StackMachineState,
    rules: MachineRules = RATIFIED_RULES,
) -> StackStepOutcome:
    """One step of nested interception.

    The stack-specific rules are: a Proceed enters the next proxy layer while
    one remains, and an inner Delivered result resumes the suspended
    enclosing handler (unchecked, as the enclosing Proceed is typed at its
    source arm).  Every other transition is ``step``.
    """

    active = state.active
    if terminal(active):
        if isinstance(active, DeliveredState) and state.continuations:
            continuation = state.continuations[-1]
            return StackStepOutcome(
                StackMachineState(
                    events=state.events,
                    depth=continuation.depth,
                    active=HandlerState(
                        continuation.event,
                        continuation.remaining,
                        active.result,
                    ),
                    continuations=state.continuations[:-1],
                ),
                True,
                "stack_return_to_outer_handler",
            )
        return StackStepOutcome(state, False, "terminal")

    if (
        isinstance(active, HandlerState)
        and active.remaining
        and isinstance(active.remaining[0], Proceed)
        and state.depth + 1 < len(state.events)
    ):
        inner = state.events[state.depth + 1]
        return StackStepOutcome(
            StackMachineState(
                events=state.events,
                depth=state.depth + 1,
                active=StubState(inner, inner.spec.program.instructions),
                continuations=state.continuations
                + (
                    StackContinuation(
                        state.depth,
                        active.event,
                        active.remaining[1:],
                    ),
                ),
            ),
            True,
            "stack_proceed_enter_inner",
        )

    outcome = step(active, rules)
    return StackStepOutcome(
        StackMachineState(
            events=state.events,
            depth=state.depth,
            active=outcome.state,
            continuations=state.continuations,
        ),
        outcome.advanced,
        outcome.event,
    )


@dataclass(frozen=True)
class StackMachineRun:
    terminal: StackMachineState | None
    events: tuple[str, ...]
    invariant_holds: bool
    steps: int
    refused: tuple[str, ...] = ()


def run_stack(
    state: StackMachineState,
    rules: MachineRules = RATIFIED_RULES,
    *,
    max_steps: int = 256,
) -> StackMachineRun:
    names: list[str] = []
    invariant = stack_state_invariant(state, rules)
    for index in range(max_steps):
        outcome = stack_step(state, rules)
        if not outcome.advanced:
            if outcome.event != "terminal":
                names.append(outcome.event)
            return StackMachineRun(
                state,
                tuple(names),
                invariant and terminal(state.active),
                index,
            )
        state = outcome.state
        names.append(outcome.event)
        invariant = invariant and stack_state_invariant(state, rules)
    return StackMachineRun(state, tuple(names), False, max_steps)


def run_stack_to_terminal(
    specs: tuple[MachineSpec, ...],
    rules: MachineRules = RATIFIED_RULES,
    *,
    max_steps: int = 256,
) -> StackMachineRun:
    """Run a same-surface (untransformed) proxy stack to a terminal state."""

    built = start_stack(specs, rules)
    if not built.ok or built.state is None:
        return StackMachineRun(None, (), False, 0, built.reasons)
    return run_stack(built.state, rules, max_steps=max_steps)


def site_of_source_arm(event: MediationEvent) -> SiteKey:
    """The Site an inner layer must present: the enclosing source arm."""

    return site_from_arm(event.source)
