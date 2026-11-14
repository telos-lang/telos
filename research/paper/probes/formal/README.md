# Shared formal workspace

This directory contains the common Coq/Rocq research development.

## Dependency graph

1. `FiniteDispatchCore.v` — shared finite subtype/route/selection kernel.
2. `ExactCallEncoding.v` — structural-to-runtime key encoding layer.
3. P1 extension: `BehaviorWorldSeed.v`, `SemanticProjection.v`, `MixedWorldMachineOutline.v`, `FirstResults.v`, `AssumptionAudit.v`.
4. P3 extension: `TypedInterceptionSeed.v`, `TypedInterceptionNegative.v`, `TypedInterceptionRekey.v`, `TypedInterceptionMachine.v`.

The behavior-world-specific README, historical first-results record, machine obligations, and architect handoff were moved under `research/paper/behavior-world-refinement/infrastructure/formal/`. Their historical status is unchanged.

## Formal boundary

The shared kernel should prove dispatch facts once. The P1 and P3 extensions may import those results but must not exchange desired conclusions as axioms.

For P3, the initial formal target is deliberately smaller than full Telos:

- result mapping, not argument mapping;
- finite route sets;
- already-ground generic descriptors;
- exact selectors, with rest dispatch as an extension lemma;
- fixed-world core semantics first;
- live-world escaped `Proceed` only through an explicit dependency on the certified P1 theorem.

`TypedInterceptionSeed.v` defines the abstract Site/Arm/Rekey/Proceed vocabulary and structural refinement lemmas. `TypedInterceptionNegative.v` adds the concrete non-join-preserving witness and positive boundary control. `TypedInterceptionRekey.v` makes the result-only arm mapping functional and proves its structural shape/uniqueness properties. `TypedInterceptionMachine.v` adds the fixed-surface small-step handler/Proceed/final-bypass calculus with authored local preservation/progress theorem source. All remain source-only until an explicit proof-assistant gate is run and recorded.

## Proof hygiene

No paper theorem may be promoted when it depends on `Admitted`, an unreviewed custom axiom, an oracle that states the desired selection/result property, or a production-correspondence assumption disguised as a calculus premise. `Print Assumptions` output belongs with every promoted theorem family.
