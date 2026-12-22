# Checkpoints

> [T0232 — Qualify type operations and reflection across source and artifacts](../../../../tasks/open/lang.type-operations-and-reflection.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


The sequence is dependency-driven. Later checkpoints may be investigated in parallel, but they cannot be declared complete while an earlier representation/authority prerequisite remains broken.

| ID | Checkpoint | Primary gate |
|---|---|---|
| C0 | [Representation closure](C0-representation-closure.md) | semantic buildability + exhaustive variant audit |
| C1 | [Static kinded execution](C1-static-kinded-execution.md) | explicit compositional result domains |
| C2 | [Type algebra and identity](C2-type-algebra-identity.md) | laws, normalization, equality/hash |
| C3 | [Reflection and artifacts](C3-reflection-artifacts.md) | canonical round trips + relocation |
| C4 | [Membership and narrowing](C4-membership-narrowing.md) | one membership kernel + testability |
| C5 | [Portable execution](C5-portable-execution.md) | V24–V27 + source-denied proofs |
| C6 | [Performance and integration](C6-performance-integration.md) | bounded cost + substantial packages |

A checkpoint closes only with evidence recorded in the plan/journal or promoted implementation record.
