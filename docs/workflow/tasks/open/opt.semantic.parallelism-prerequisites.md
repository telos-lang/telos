---
ticket_code: T0130
---

# opt.semantic.parallelism-prerequisites — Introduce deterministic bounded compiler-internal parallelism only after locality work

Priority: **P2 / deferred**  
State: **OPEN / serial scheduler source-confirmed**  
Primary sources: `telos-semantic/src/db/scheduler.rs`, semantic provider/session code, lowering code  
Coordinates with: [opt.compile.package-build-scheduling-and-incrementality](opt.compile.package-build-scheduling-and-incrementality.md) and package scheduler [opt.compile.package-dag-bounded-parallel-scheduler](../closed/opt.compile.package-dag-bounded-parallel-scheduler.md)  
Prerequisites: opt.runtime.allocation-and-memory-observability plus major P0/P1 locality work.

## Scope clarification

opt.compile.package-dag-bounded-parallel-scheduler concerns package-DAG scheduling. This ticket concerns **compiler-internal semantic/lowering tasks inside one package/workspace**.

They must coordinate worker budgets to avoid:

```text
package workers × semantic workers × Rust build workers
```

oversubscription.

## Verified current state

`QueryScheduler` is:

```rust
BTreeSet<QueryKey>
```

and `pop_next` takes the next canonical key. It is a deterministic serial worklist.

The LSP runs analysis on a background worker and supports cancellation/latest-wins behavior, but that does not mean semantic provider execution itself is parallel.

## Hard readiness gates

Do not begin general semantic workers until:

- opt.semantic.inference-worklist-solver–004 remove major repeated checker work;
- opt.semantic.row-solver-transaction-journal–007 reduce local allocation pressure;
- opt.semantic.persistent-snapshot-roots removes coarse publication copying;
- opt.semantic.incremental-lowering-query-graph provides module lowering product boundaries;
- opt.runtime.allocation-and-memory-observability measures memory and task work.

Otherwise parallelism risks making inefficient work happen concurrently.

## Recommended first target: module lowering

After opt.semantic.incremental-lowering-query-graph, independent ModuleLoweringSemantics tasks have:

- immutable semantic snapshot inputs;
- module-scoped output;
- obvious deterministic commit order.

This avoids the hardest canonical TypeStore mutation problem.

## Semantic provider parallelism constraints

Callable/proof providers may create canonical types. Naively sharing `&mut TypeStore` behind a mutex can:

- serialize the hot part;
- introduce lock contention;
- make ID assignment scheduling-dependent if ordering changes.

Possible future architectures:

### Task-local ephemeral store delta
Worker reads immutable frozen/current base, creates local structural candidates, then deterministic merge/rebind at commit.

### Canonicalization service
Workers request canonical structural keys; service assigns identities according to a deterministic policy independent of OS completion order.

Both require significant proof and are not prerequisites for module-lowering parallelism.

## Scheduler requirements

- explicit ready/dependency tracking;
- bounded worker count;
- optional memory budget;
- duplicate task suppression;
- cancellation propagation;
- coherent commit boundary;
- deterministic output ordering;
- failure blocks dependents and preserves prior snapshot;
- no cross-task mutable diagnostic order dependence.

## Determinism tests

Run same source repeatedly under:

- 1 worker;
- 2 workers;
- 4 workers;
- injected/randomized completion delays.

Compare:

- semantic fingerprints;
- diagnostics ordering/content;
- module lowering stable representations;
- artifact bytes where deterministic;
- runtime behavior.

## Memory acceptance

Report:

- per-worker scratch peak;
- total allocations;
- peak RSS;
- latency;
- task parallelism achieved.

A speedup that blows past the chosen memory envelope is not automatically acceptable.

## Closure

First implementation should parallelize one safe layer and demonstrate deterministic results, bounded memory, cancellation/failure correctness, and real latency improvement on a broad independent frontier without regressing chain workloads.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.compile.package-dag-locality](opt.compile.package-dag-locality.md), [opt.compile.remaining-hotspots-and-deferrals](opt.compile.remaining-hotspots-and-deferrals.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.
