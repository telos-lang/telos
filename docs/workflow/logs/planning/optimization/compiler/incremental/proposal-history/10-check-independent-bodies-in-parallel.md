> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 10 · Execute independent callable checks concurrently with ordered publication

Scoped ticket [T0130](../../../../../../tasks/planned/opt.semantic.parallelism-prerequisites.md). The acceptance audit records the remaining proposal scope and qualification limits.


**Priority P1 for unavoidable CPU on multicore machines.** Begin with module functions after reuse and scheduling. This is a substantial architecture change. Prove there is enough independent work left after [07](../../../../../../plans/optimization/compiler/incremental/07-schedule-bodies-by-observed-producers.md) before implementing concurrency.

## What can overlap

In the [pinned warm Ecom trace](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json), 228 checker spans under module-function requests sum to about 327 ms, with a longest single invocation of 10.7 ms. First executions of 188 distinct functions account for 249.5 ms. In the [cold closure](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json), declaration bodies in Hypothesis alone account for about 421 ms including repeats. This distribution justifies measuring parallel width. It does not prove independence or linear speedup.

`telos-semantic/src/session.rs` runs the initial pass one body at a time. In `db/query.rs` the reuse gate precedes provider dispatch. The checker receives an observation DB, signatures, resolver, dispatch and a mutable TypeStore. The result includes observed reads, pending demands, control and budget state. Effective signatures can change before the next body. Concurrent mutation of these shared objects would break serial semantics.

## Fixed execution contract

One semantic coordinator owns the transaction, ready states, type identity, diagnostics, convergence queue and publication. Workers compute unpublished results over a frozen input generation. They may never mint canonical identities or independently make observations current.

1. **Measure first.** Trace actual provider misses, dependencies, writes, store mutations and relative ordering for the initial module-function pass. Compute a dependency-respecting schedule and critical path with per-body measured durations, excluding repeated work already removed. Include serial validation and interning. Stop if representative batches are too narrow to cover setup costs.
2. **Extract serial prepare, evaluate and commit.** Keep cache checks, input formation, declaration currentness and discard decisions at their original logical position. First run with one worker inline. Make observer reads explicit and complete, including negative dispatch, static definitions, source attachments, availability, module values, return validation and controls. Any untracked mutable read excludes the body. Do not discard future products early to prepare a batch.
3. **Prove isolation before threading.** Evaluate a shadow batch with read-only inputs and worker-local inference and type storage. `types/store.rs::fork_from_baseline` preserves prefix slots and gives a fresh store ID. It supplies no automatic merge contract. Start with outputs that reference verified prefix entries only and no mutation of existing rows. For useful coverage, record ordered intern operations and replay them through the owner in serial order with complete relocation of every dependent type, kind, parameter, static, proof, binding and observation field. Preserve serial allocation effects even for intermediate nodes. Fall back to serial execution on unsupported writes or unprovable relocation. Never cast a fork-local numeric ID into the owner's namespace.
4. **Commit in the original deterministic order.** Recheck eligibility and input against current owner state. Use the live observation validator in `db/mod.rs` and ordinary publication, including pending lazy roots, blocked demands and convergence. Missing authority, stale reads or changed context discard the speculative result and execute the normal query once. Perform speculative replay inside a rollback boundary. Validate products in the receiving store. Preserve terminal ordering, per-query and SCC budgets, cancellation points and failed-revision recovery. A worker must not cause an extra logical budget charge.
5. Only then introduce bounded scoped execution. Audit thread-local identity, native, prelude and observer state and non-thread-safe resolver interiors. Share immutable representations only. Use the command's job budget across package and body scheduling. Bound in-flight bytes, cancel later jobs on a terminal, and disable speculation for small batches or excessive retries.

## Proof and go/no-go

Use independent large bodies, diamonds, an inferred-return chain, witness changes, recursive calls, equal empty buckets, late static demands, conflicting generic allocations and cancellation. Compare the serial oracle against 1, 2 and 4 workers with deliberately reversed completion. Require identical diagnostics and order, published identities, observation edges, return knowledge, projected requirements, currentness, canonical exports and failures. Verify no leaked worker IDs or unpublished writes after rollback.

Report accepted worker coverage by **checker time**, wasted attempts, longest chain, coordinator time, memory, total CPU and observer-off wall at each width. Compare against the optimized serial path, including [03](../../../../../../plans/optimization/compiler/incremental/03-share-native-dispatch-in-impl-and-trait-passes.md). Count package-level parallelism separately. Keep serial as default until representative cold and warm checks show repeatable whole-command improvement with bounded memory and identical semantics.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.


## Current-tree implementation blueprint (2026-12-12)

Do not add threads to the current checker loop directly. First extract a serial `prepare → speculative evaluate → ordered commit` contract and prove it with one inline worker. Concurrency is the final step, not the first.

### Files and symbols

- `telos-semantic/src/session.rs`
  - initial module-function/body pass
  - convergence coordinator
- `telos-semantic/src/db/query.rs`
  - callable-body preparation/reuse/provider/publication
- `telos-semantic/src/types/store.rs`
  - `fork_from_baseline`
- checker body/inference result types used by callable analysis
- semantic parallelism/determinism tests

### 1. Extract a serial prepared-work record

At the current logical position, after reuse/currentness decisions but before provider execution, form:

```rust
struct PreparedBodyWork {
    ordinal: u32,
    key: QueryKey,
    callable: CallableId,
    input_fingerprint: InputFingerprint,
    frozen_inputs: FrozenBodyInputs,
}
```

`FrozenBodyInputs` must contain every read-only input required by evaluation: source/body/range, declared contract, generic/receiver state, hierarchy/resolver snapshot or immutable view, dispatch, module/link/availability facts and exact semantic observation authority generation.

If any input is mutable or cannot be frozen completely, mark the body ineligible and execute the existing serial query.

Preparation remains serial and must not discard or mutate future products early just to build a batch.

### 2. Run speculative evaluation inline first

Add a worker-local evaluation function:

```rust
fn evaluate_prepared_body(
    work: &PreparedBodyWork,
    store: &TypeStore,
    cancel: &CancellationToken,
) -> SpeculativeBodyResult;
```

Start by calling it inline on the coordinator thread. Its result contains no published query state:

```rust
struct SpeculativeBodyResult {
    ordinal: u32,
    analysis: CallableAnalysis,
    observations: OrderedObservations,
    intern_log: WorkerInternLog,
}
```

Diagnostics/observations/products remain private until commit.

### 3. Isolate TypeStore mutations

Evaluate against `TypeStore::fork_from_baseline` or equivalent worker-local storage. Never copy a worker-local numeric `TypeId`, `KindId`, parameter ID, static ID or proof ID directly into the owner store.

The first eligible cohort should require that all result references point into the verified shared baseline prefix and that evaluation creates no canonical interned nodes that escape.

This deliberately small cohort proves the control-flow architecture before relocation machinery.

### 4. Add deterministic intern replay only if coverage requires it

For broader coverage, record worker interning operations in deterministic request order:

```rust
struct WorkerInternLog {
    operations: Vec<PortableInternOperation>,
}
```

At commit, replay those operations into the owner `TypeStore` in original serial body order and construct a complete worker→owner relocation map.

Relocate every dependent field in analysis, kinds, parameters, static values, proofs, bindings and observations. If any worker-local identity lacks a proven relocation, discard the speculative result and execute the original serial provider once.

### 5. Commit strictly in original deterministic order

The coordinator owns publication. For each speculative result in source/canonical ordinal order:

1. recheck prepared input/currentness against live owner state;
2. replay/relocate intern operations if needed;
3. validate observations through the ordinary live validator;
4. publish through existing query/product APIs;
5. run effective-signature/dispatch/convergence effects at the same logical point as serial execution.

A stale speculative result is thrown away and the normal query executes exactly once.

Perform relocation/publication inside the existing rollback transaction boundary.

### 6. Preserve logical budgets and terminal ordering

Speculation must not create an extra logical query-budget charge. Record the evaluation's logical charge and debit once on accepted commit; if exact replay cannot preserve the old exhaustion boundary, exclude that body from parallel evaluation.

Cancellation and diagnostics remain ordered by the coordinator. Later worker completion never outranks an earlier serial terminal.

### 7. Only then introduce scoped parallel evaluation

After one-worker parity, run eligible prepared bodies through a bounded scoped executor using the same command-level permit source as ticket 12.

Do not create nested pools. Bound in-flight result/store bytes. Stop issuing later work after a terminal becomes unavoidable and cancel unused speculative evaluations.

Disable batching for small cohorts or high stale-result/retry rates.

### Tests

Use independent expensive module functions, dependency diamonds, inferred-return chains, witness transitions, recursive calls, static demands, conflicting generic allocations and cancellation. Deliberately reverse worker completion order.

Compare 1/2/4 workers to the serial oracle for diagnostics/order, published stable identities, observation edges, return knowledge, currentness, exported artifacts and rollback state. Assert no fork-local ID survives in owner products.

### Decision gate

Remeasure only after tickets 03 and 07 reduce setup/repeat work. Report eligible checker-time coverage, speculative waste, coordinator time, CPU, memory and wall speedup. Keep serial as default if the remaining independent critical path is too narrow to amortize isolation/commit cost.
