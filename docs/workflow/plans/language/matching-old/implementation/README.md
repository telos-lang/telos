# Implementation patch map

This file translates checkpoints into reviewable patch groups. Patch IDs are planning labels, not git commit requirements.

## General patch rule

A patch should be vertically coherent: when it introduces a semantic enum variant, it should either update all exhaustive consumers in the same patch or leave the tree deliberately uncompilable only within a tightly controlled local development step, never as a committed checkpoint state.

Prefer small complete slices over large horizontal rewrites.

## C1 patch groups — Type patterns

| Patch | Contents | Primary files |
|---|---|---|
| TP1 | Pattern AST + parser + hash + parser tests | `telos-ast/src/{ast,parser,structural_hash}.rs` |
| TP2 | factor reusable membership target/classification API | `telos-semantic/src/checker/type_test.rs` |
| TP3 | PatternResolution TypeTest + resolver + binding/refinement | `match_semantics.rs`, `checker/pattern.rs` |
| TP4 | coverage TypeTest constructor/algebra | `checker/coverage/*` |
| TP5 | static evaluator TypeTest | `static_eval/pattern.rs` |
| TP6 | proof freeze/artifact/fingerprint/root closure | semantic proof/artifact/db files |
| TP7 | ExecutablePattern TypeTest + runtime emission | semantic lowering, compiler patterns, membership lowering |
| TP8 | site tests + incremental/artifact agreement | ast/semantic/core tests |
| TP9 | tooling/diagnostic polish | tooling + diagnostics |

Recommended commitability: TP1 can be independent; TP2–TP4 should land together or behind exhaustive compile updates; TP5–TP7 form the execution slice; TP8–TP9 close the checkpoint.

## C2 patch groups — Existing forms

| Patch | Contents |
|---|---|
| EP1 | phase/site parity matrix and failing regression tests |
| EP2 | Sequence domain reconciliation (List vs Array/Vector) |
| EP3 | static List rest recursive matching |
| EP4 | Record rest semantic IR + static/runtime value binding |
| EP5 | Map static execution |
| EP6 | Tuple labeled/positional runtime/static regression closure |
| EP7 | variant-family + or staging stress fixes |
| EP8 | tooling syntax round-trip corrections |
| EP9 | pattern-site parity tests including required `for` mismatch |

Do not combine EP2/EP4 with product syntax work.

## C3 patch groups — Nominal Product

| Patch | Contents |
|---|---|
| PP1 | ratified source AST/parser classification |
| PP2 | Product PatternResolution + owner/component resolution |
| PP3 | viewer authority + slot-only diagnostics |
| PP4 | Product coverage/refinement |
| PP5 | static Product matching; remove Data-via-Variant path |
| PP6 | artifact/fingerprint closure |
| PP7 | executable Product projection |
| PP8 | generic runtime Product emission |
| PP9 | virtual/scalar-replacement optimization |
| PP10 | tooling + cross-viewer tests |

PP9 is optional for semantic completion; generic runtime execution must land first.

## C4 patch groups — Cross-cutting closure

- PF1: recursive proof aggregation.
- PF2: coverage reference/differential tests.
- PF3: witness model/formatter.
- PF4: artifact source-denied round trips.
- PF5: incremental invalidation corpus.
- PF6: Generate Match/missing cases round-trip.
- PF7: diagnostic deduplication/authority audit.

## C5 patch groups — Performance

Each optimization patch needs before/after evidence.

- OPT1: decision-tree/DAG sharing.
- OPT2: variant switch specialization.
- OPT3: membership reuse.
- OPT4: Product projection fusion.
- OPT5: List rest allocation reduction.
- OPT6: Record/Map lookup batching.
- OPT7: scratch-frame/liveness.
- OPT8: virtual/materialized matcher unification.

## Patch receipt template

For each completed patch record:

```text
Patch:
Checkpoint:
Invariant IDs:
Traceability rows:
Files:
Behavior changed:
Behavior intentionally unchanged:
Diagnostics:
Artifact/fingerprint impact:
Tests:
Known blockers:
Performance evidence:
```

This makes handoff/review state auditable without relying on chat history.
