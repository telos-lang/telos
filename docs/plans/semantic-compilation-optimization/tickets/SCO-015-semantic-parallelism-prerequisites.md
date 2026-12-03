# SCO-015 — Prepare deterministic bounded semantic parallelism

Priority: **P2 / deferred until locality work lands**  
State: **OPEN / serial architecture confirmed**  
Parents: OPT-016, OPT-023 where package scheduling overlaps  
Primary sources: `telos-semantic/src/db/scheduler.rs`, `session.rs`, checker/provider code, compiler lowering  
Depends on: SCO-001–SCO-011 substantially complete and SCO-014 evidence.

## Problem

Semantic query execution is predominantly serial. `QueryScheduler` is a deterministic `BTreeSet<QueryKey>` worklist, and LSP background execution moves work off the request thread but does not execute independent semantic queries in parallel.

Parallelism can reduce latency on large affected frontiers, but applying it now would risk:
- multiplying allocation pressure;
- racing canonical TypeStore mutation;
- nondeterministic ID assignment/artifact output;
- increased peak RSS;
- complicated cancellation/transaction semantics.

This ticket therefore defines prerequisites and a safe staged design rather than authorizing immediate threading.

## Readiness gates

Do not implement worker parallelism until:

1. inference/relation hot loops are work-efficient (SCO-001–004);
2. row/substitution hot allocation is reduced (SCO-005–007);
3. snapshot publication is delta-based (SCO-010);
4. lowering has reusable module/product boundaries (SCO-011);
5. memory/allocator counters exist (SCO-014);
6. providers selected for parallel execution can run from immutable inputs with bounded local scratch.

## Candidate parallel units

Rank by expected safety:

### A. Independent module lowering

After SCO-011, independent `ModuleLowering` recomputations are strong candidates because semantic snapshots are immutable inputs and output can be committed in deterministic module order.

### B. Independent callable bodies

Potentially valuable, but many body providers may intern canonical types. Requires a deterministic canonical-store strategy.

### C. Proof/conformance SCCs

Parallelize only distinct SCCs whose candidate/hierarchy inputs are immutable and whose proof outputs do not require order-dependent mutation.

### D. Module semantic SCCs

Higher-level option if query/provider dependencies can be partitioned cleanly.

## Canonical TypeStore problem

Do not put one mutex around the mutable TypeStore and call the design complete. That can serialize hot paths while adding contention.

Preferred directions:

### Worker-local ephemeral construction + deterministic merge

Workers operate against immutable/frozen store plus task-local interned candidates. Results are merged/canonicalized at a deterministic commit boundary.

### Deterministic canonicalization service

Workers submit structural keys; a dedicated deterministic allocator assigns IDs according to canonical ordering/commit sequence independent of OS scheduling.

Both are substantial designs. Start parallelism with stages that do not need new canonical IDs where possible, especially lowering.

## Scheduling model

Use bounded ready queues based on explicit dependency completion. Required properties:

- maximum worker count;
- optional memory-budget cap;
- latest-wins cancellation for LSP;
- no duplicate execution of same query/product;
- deterministic publication ordering;
- failure blocks dependents but does not corrupt unrelated completed products;
- transaction boundary commits a coherent snapshot only.

## Memory policy

Parallel speedup is rejected if peak RSS increases beyond the explicit budget without an approved trade-off. Record:
- worker count;
- per-worker scratch peak;
- total allocation bytes;
- peak RSS;
- critical-path time;
- throughput.

The default worker count should not simply equal logical CPUs if semantic tasks are memory-heavy.

## Tests

- deterministic output across 1/2/4 workers and repeated schedules;
- injected randomized task completion order;
- cancellation while workers active;
- provider failure with dependent tasks;
- no duplicate provider execution;
- no partial snapshot publication;
- lowering output byte/semantic equality;
- memory-bound scheduler behavior;
- single dependency chain does not spawn useless parallel work.

## Acceptance

A first parallel implementation should target one safe layer, preferably module lowering, and demonstrate:
- deterministic results;
- bounded memory;
- measurable latency improvement on a genuinely parallel frontier;
- no regression on single-chain workloads;
- correct cancellation/failure atomicity.

## Non-goals

- parallelizing every query;
- nondeterministic canonical ID assignment;
- using parallelism to compensate for repeated/full-scan work;
- package DAG scheduling already owned by OPT-023 except where compiler-internal worker coordination matters.
