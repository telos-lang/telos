# SCO-015 — Introduce deterministic bounded compiler-internal parallelism only after locality work

Priority: **P2 / deferred**  
State: **OPEN / serial scheduler source-confirmed**  
Primary sources: `telos-semantic/src/db/scheduler.rs`, semantic provider/session code, lowering code  
Coordinates with: [OPT-016](../../optimization/tickets/OPT-016-package-build-scheduling-and-incrementality.md) and package scheduler [OPT-023](../../optimization/tickets/OPT-023-package-dag-bounded-parallel-scheduler.md)  
Prerequisites: SCO-014 plus major P0/P1 locality work.

## Scope clarification

OPT-023 concerns package-DAG scheduling. This ticket concerns **compiler-internal semantic/lowering tasks inside one package/workspace**.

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

- SCO-001–004 remove major repeated checker work;
- SCO-005–007 reduce local allocation pressure;
- SCO-010 removes coarse publication copying;
- SCO-011 provides module lowering product boundaries;
- SCO-014 measures memory and task work.

Otherwise parallelism risks making inefficient work happen concurrently.

## Recommended first target: module lowering

After SCO-011, independent ModuleLoweringSemantics tasks have:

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

The [next-wave program](../../semantic-compilation-next-wave/README.md) owns the concrete residual execution slices: [SCN-017](../../semantic-compilation-next-wave/tickets/SCN-017-package-dag-locality.md), [SCN-022](../../semantic-compilation-next-wave/tickets/SCN-022-remaining-hotspots-and-deferrals.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.
