# Candidate HOF pass placement and dependency order

State: provisional research synthesis.

## Key ordering

```text
semantic checking / existing target authority
        |
advisory callable-value propagation (candidate nomination)
        |
formal/fail-closed HOF admission
        |
higher-order worker or exact-body specialization
        |
closure/capture elimination where proven
        |
lazy Iter traversal lowering
        |
IASR / representation cleanup
        |
existing bytecode/native lowering
```

## Existing-ticket ownership

- T0070 owns general statically-selected direct invocation.
- T0022 owns the general exact-call checked-body/inlining substrate.
- T0047 owns collection cursor/per-element allocation fast paths.
- T0026/IASR owns product scalarization across call boundaries.
- HOF should own first-class callback target propagation, block-specific specialization legality, and producer-consumer fusion composition.

## Why target propagation precedes closure elimination

Target knowledge is needed even when the Block must remain materialized. Environment elimination needs stronger capture/lifetime/context facts and should consume target identity rather than discover it independently.

## Why T0022 body work is strategically important

A general HOF worker needs checked callee body availability for the higher-order function and block body/capture mapping for the callback.

The sacred inliner is not a substitute:
- it is syntax-local;
- it does not map arbitrary callback parameters;
- its non-local-return correctness relies on executing in the original home frame.

Avoid creating a second general checked-body IR under HOF.

## Lazy Iter placement

First specialize callback/adapter calls enough to expose one traversal. Then determine whether direct consumer-passing simplification is sufficient.

Only if nested pull control flow remains opaque should a compiler-only Yield/Skip/Done stepper be introduced.

## Eager collection lane

Eager deforestation is later and separate because materialization/effect timing is part of the semantic contract.

## Compile-time constraints

Use existing advisory union and solver budgets where possible. Add code-generation specialization budgets separately. Every optimization budget miss is a fallback, not a compilation failure.
