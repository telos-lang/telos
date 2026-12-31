# Matching completion checkpoints

> [T0231 — Complete pattern matching across semantic and executable paths](../../../../tasks/open/lang.pattern-matching-closure.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


The detailed checkpoint files are authoritative for implementation sequencing inside this planning workspace.

## Dependency graph

```text
           C0
          /  \
        C1    C2
          \  /
           C4
          /
        C3   (syntax ratified 2026-12-01; C4 may close non-Product work first)
          \
           C4 Product closure
             |
             v
            C5
```

Practical ordering:

1. C0 decisions.
2. C1 can start immediately after boundary lock.
3. C2 repairs already-live forms.
4. C3 syntax is ratified; coordinate C3 with C2 structural cleanup.
5. C4 closes all implemented forms; non-Product work may be staged independently of C3.
6. C5 only after semantic correctness.

## Checkpoints

### [C0 — Authority and contract lock](C0-authority-and-contract-lock.md)

Resolves Sequence/Record/Map/`for`/Product surface ambiguities. No broad code feature work.

### [C1 — Type patterns through one membership kernel](C1-type-patterns-one-membership-kernel.md)

Implements normative `name is T` from parser to static/runtime/artifacts/tooling.

### [C2 — Existing pattern parity](C2-existing-pattern-parity.md)

Repairs all forms already accepted by the parser, including the concrete List-domain, Record-rest, static-Map, and static-rest defects.

### [C3 — Nominal Product patterns](C3-nominal-product-patterns.md)

Adds Product semantics using DataComponentId and viewer projection authority. Product/Variant identity remains separate.

### [C4 — Proof, coverage, artifact, tooling closure](C4-proof-coverage-artifact-tooling-closure.md)

Generalizes recursive proof composition, validates residual algebra, closes persistence/incremental/tooling.

### [C5 — Lowering and performance stabilization](C5-lowering-and-performance-stabilization.md)

Optimizes the executable matcher after correctness.

## Checkpoint completion rule

Every checkpoint receipt must state:

- invariant IDs preserved;
- gap IDs closed;
- requirements rows satisfied;
- source files changed;
- diagnostics added/changed;
- artifact/fingerprint changes;
- tests run and results;
- unresolved blockers;
- any intentionally deferred cells in the parity matrix.

A checkpoint is not complete because “all tests I ran pass” if the semantic/artifact/site matrix is incomplete.
