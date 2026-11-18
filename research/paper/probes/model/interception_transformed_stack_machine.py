"""Operational transformed-stack composition for P3 (TI-P6T).

The same nested-interception driver as ``interception_machine`` with mapped
frames admitted.  A mapped frame transforms only its own handler return; a
child proxy still returns into the enclosing Proceed and therefore must
deliver inside the enclosing retained source arm result.  Composition is
staged: the static boundary certificate of ``interception_transformed_stack``
is checked at construction and on every reachable stack state.
"""

from __future__ import annotations

from .interception_machine import (
    RATIFIED_RULES,
    MachineRules,
    MachineSpec,
    StackMachineRun,
    StackMachineState,
    run_stack,
    stack_state_invariant,
    start_stack,
)
from .interception_transformed_stack import (
    check_transformed_stack_boundaries,
)


def transformed_stack_state_invariant(
    state: StackMachineState,
    rules: MachineRules = RATIFIED_RULES,
) -> bool:
    return (
        stack_state_invariant(state, rules)
        and check_transformed_stack_boundaries(state.events).ok
    )


def run_transformed_stack_to_terminal(
    specs: tuple[MachineSpec, ...],
    rules: MachineRules = RATIFIED_RULES,
    *,
    max_steps: int = 256,
) -> StackMachineRun:
    """Build, certify and run a stack whose frames may be transforming."""

    built = start_stack(specs, rules, allow_transform=True)
    if not built.ok or built.state is None:
        return StackMachineRun(
            None,
            (),
            False,
            0,
            tuple("TSTACK_" + reason for reason in built.reasons),
        )
    boundary = check_transformed_stack_boundaries(built.state.events)
    if not boundary.ok:
        return StackMachineRun(
            None,
            (),
            False,
            0,
            tuple("TSTACK_" + reason for reason in boundary.reasons),
        )
    run = run_stack(built.state, rules, max_steps=max_steps)
    return StackMachineRun(
        run.terminal,
        run.events,
        run.invariant_holds
        and run.terminal is not None
        and transformed_stack_state_invariant(run.terminal, rules),
        run.steps,
        run.refused,
    )
