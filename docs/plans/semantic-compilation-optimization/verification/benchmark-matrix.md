# Verification and benchmark matrix

## General rule

Every optimization must compare **semantic correctness first, structural work second, wall time/memory third**. A faster wrong answer, fast failure, or budget increase is not an optimization.

## Edit classes

| Edit/workload | Expected semantic behavior |
|---|---|
| No-op retained update | zero provider recomputation |
| Comment/span-only edit | executable semantics unchanged; presentation/diagnostic spans update as required |
| Private body edit, same inferred contract | owning body rechecks; unrelated bodies/signatures/proofs remain reused |
| Body edit changing inferred public result | exact dependent signature/interface closure updates |
| Public signature edit | affected importers and call sites revalidate |
| Generic constraint edit | exact generic/proof consumers update |
| Add/remove conformance | candidate/proof/dispatch dependents update |
| Field/default/init lifecycle edit | constructor and exact lifecycle consumers update |
| Static constant edit | static consumers update; unrelated bodies remain reused |
| Module add/remove/import edit | exact topology/interface closure updates |
| Failed/cancelled edit | no partial current snapshot publication |

## Solver stress matrix

- generic chains with 10/100/1,000+ constraints;
- alias-heavy inference;
- lower/upper-bound fan-in;
- repeated equivalent subtype obligations;
- nested union/intersection relations;
- tuple/pack/labeled-pack relations;
- open/closed record rows;
- long row alias chains;
- type-lambda/projection substitution;
- associated-type/conformance-heavy calls.

## Required counters

### Inference

- constraints generated;
- constraints evaluated;
- constraint requeues;
- maximum queue length;
- variable mutations;
- alias/union operations;
- lower/upper bound insertions;
- fallback/full-scan count (target zero in normal solver).

### Relation

- top-level relation requests;
- unique pair/mode computations;
- memo hits;
- memo misses;
- recursive in-progress hits;
- stable result inserts;
- scratch allocations or equivalent proxy counters;
- relation steps charged.

### Row solving

- normalization requests/hits;
- row checkpoint count;
- undo entries;
- rollback count;
- lacks lookup/probe count;
- full solver clones (target zero after SCO-005).

### Publication/lowering

- snapshot full-map materializations;
- roots retained/replaced;
- executable modules rebuilt/reused;
- callable/module lowering products recomputed/reused;
- runtime-root/call-environment products recomputed/reused.

### Memory

When an allocation-counting build is enabled:

- allocated bytes by major phase;
- allocation count;
- peak live bytes or phase RSS;
- retained semantic product bytes where measurable.

## Correctness oracle

For every incremental scenario:

1. run retained/incremental update;
2. run a fresh cold analysis/build of the same final sources;
3. compare diagnostics and stable semantic/artifact projections that are expected to be deterministic;
4. execute relevant tests where runtime semantics are affected.

Do not compare ephemeral local IDs across independently constructed stores unless the architecture guarantees stability. Compare stable fingerprints/serialized forms/behavior instead.

## Performance qualification

Use the existing optimization workspace protocol and observability infrastructure. For wall-time claims use matched release builds, isolated artifacts/state, pinned source/toolchain/Universe fingerprints and multiple successful trials. Debug timings are diagnostic only.

## Ticket closure

A ticket is CLOSED only when:

- all ticket-specific tests pass;
- cold-vs-incremental equivalence is demonstrated where relevant;
- structural target counters meet the stated invariant;
- no budget was simply increased;
- performance evidence is recorded if the ticket claims throughput/memory improvement;
- parent optimization ticket/status is updated.
