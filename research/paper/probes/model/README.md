# Shared finite reference model

The Python modules in this directory form a common research model for both papers. They are not the Telos implementation.

## Module strata

### Shared dispatch kernel

`core.py`, `semantic.py`, `checker.py`, `projection.py`, and related generators encode the finite typed-dispatch substrate: exact types, route arms, unique-least selection, call domains, result monotonicity, structural certificates, and reference checking.

### Behavior-world extension

`machine.py`, `incremental.py`, `retention.py`, `reclamation.py`, `history.py`, and associated modules model P1 concerns: immutable/current worlds, publication, retained dependencies, code/body linkage, mixed-world execution, incremental validation, and lifetime.

### Interception extension

`interception.py` adds P3-only concepts on top of the shared kernel: Site/Arm keys, machine-constructed invocation evidence, mapped-route correspondence, arm-indexed Rekey, Proceed reselection, stack chains, finality/rest boundaries, and finite result-transform/join witnesses. `interception_examples.py` contains the canonical admitted site-only counterexample fixture. `interception_machine.py` adds the fixed-surface Stub/Handler/Target/Done operational layer and delegates every source/target selection back to the shared selector. It now also contains a bounded `StackHandoffState` transition: for same-surface ordinary stacks, the next inner Site must equal the outer selected Arm in selector, fixed G, arguments, and result. Transformed stack handoff and full nested unwind remain explicit later work. These modules must not implement a second route selector.

`proxy.py` predates the P3 split and models bounded fixed-shape forwarding/`Proceed` for the behavior-world paper. P3 should reuse only the parts whose semantics agree with the typed-interception specification; otherwise the interception extension owns the stricter rule.

## Authority rule

The model distinguishes:

- declarative/static premises;
- independently computed reference selection;
- hypothetical unsound rules used only for negative witnesses;
- positive dual-index construction.

Do not create an `InvocationEvidence` directly in a paper example and then treat its invariants as tested. Production correspondence must show that the compiler/runtime derives it from the actual selected arm.

## Execution status

New interception source introduced by the paper reorganization is authored but not run. Existing historical execution claims, where any, remain documented under the behavior-world paper's moved status files.
