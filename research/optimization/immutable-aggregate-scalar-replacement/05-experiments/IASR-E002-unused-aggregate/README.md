# IASR-E002 — unused aggregate versus unused storage

## Question

When a constructed immutable product is never observed as a value, which work may be eliminated and which construction obligations must still execute?

This experiment separates **aggregate storage elimination** from **constructor/effect elimination**.

## Current LANG005 baseline

Current planner behavior is conservative:

- a transparent product with zero projections and zero whole-value uses is rejected as NoProfitableVirtualUse;
- therefore E002 is not a claim about an existing optimization;
- it qualifies a future dead/unused-product extension.

## Required distinctions

### Ordinary product

For:

    let unused = Pair(effectA(), effectB())

the final aggregate object may be unnecessary, but source argument expressions must still execute once in source order and preserve failures.

### Represented Data

For a component backed by StorageRepresentation:

    let unused = Wrapped(effectfulLogical())

canonical construction additionally executes StorageRepresentation.initialize at construction time. Under the live contract initialize is ordinary Telos code and may mutate state or raise.

Removing the DataObject/ProductStorage allocation does not authorize removing initialize.

### Future default/body initialization

The authoritative NEXT Data model also includes omitted defaults and body structural initializers. Those are not yet carried by the live Data AST/semantic constructor model, but E002 must include them once executable. Dead aggregate storage must not become a shortcut around canonical initialization.

## Acceptance principle

An optimization may eliminate backing storage only after proving that every required construction-time computation/effect still occurs with the same ordering and failure behavior, or after obtaining explicit semantic authority that the omitted operation is unobservable.

Result liveness is not effect liveness.

## Status

DESIGNED / NOT RUN. No production implementation currently targets this case.
