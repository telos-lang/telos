---
ticket_code: T0138
---

# opt.semantic.candidate-transaction — Replace detached inference forks with rollback-local speculation

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **3 of 10** (architectural importance; execution order in plan)  
Priority: **P0**  
Estimated effort: **L**  
Expected benefit: **High when inherited solver size and speculative frequency are material**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../plans/optimization/semantic/execution/README.md)<br>
Dependencies / activation: opt.compile.qualification-baseline baseline; opt.semantic.inference-edge-worklist; verify production caller census.

## Existing ownership

- [opt.semantic.row-solver-transaction-journal](../closed/opt.semantic.row-solver-transaction-journal.md)
- [opt.semantic.inference-relation-projection-proof-work](../open/opt.semantic.inference-relation-projection-proof-work.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

`run_candidate_probe` forks inherited coordinators; `InferenceCoordinator::fork` clones types, row solver and frame maps. Contextual variant interpretation is a confirmed production caller; frequency in ordinary call paths remains to be measured. Existing row transaction machinery is a precedent, not a whole-coordinator checkpoint.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/checker/context.rs#L2538-L2556`](../../../../telos-semantic/src/checker/context.rs#L2538-L2556)
- [`telos-semantic/src/checker/inference.rs#L6265-L6280`](../../../../telos-semantic/src/checker/inference.rs#L6265-L6280)
- [`telos-semantic/src/checker/expression.rs#L6166-L6225`](../../../../telos-semantic/src/checker/expression.rs#L6166-L6225)
- [`telos-semantic/src/types/row_solver.rs`](../../../../telos-semantic/src/types/row_solver.rs)

## Required target

Speculate with nested rollback checkpoints spanning type and row inference. Cost follows mutations. Preserve the existing winner live-check path initially; separately qualify complete winner publication reuse.

## Implementation sequence

1. Inventory caller frequency and copied entries/bytes, plus every mutable field in InferenceSession, coordinator, row solver, frames, queues, provenance, residual obligations and deferred definitions. Gate broad migration on material cost.
2. Introduce coordinated checkpoints with undo offsets, allocation boundaries and generation checks. Journal representative/substitution/bound changes, watcher and queue changes, row mutations, provenance, residual and frame changes. Reuse row transaction API where composable.
3. Use rollback-safe union-find: log every path-compression mutation or use noncompressing union-by-rank during checkpoints. Define nested commit/rollback, error and cancellation cleanup; no dangling references to retired inference-local IDs.
4. Retain isolated publication/diagnostics and preserve the existing dependency observation policy, including rejected candidate search reads. Resource expenditure and cancellation remain shared, never rolled back. Monotonic TypeStore entries may survive only if no invalid local identity escapes.
5. Migrate the confirmed contextual-variant caller first with a clone reference oracle. Keep winner replay. After parity, consider recording a generation-qualified candidate delta and commit it only if all relevant solver/context authority still matches.
6. Winner reuse is optional gated subphase: require complete call specialization, contextual argument facts, coercions, evidence, dependencies, diagnostics and source attachments; otherwise continue the live application path.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No speculative semantic publication, no rollback of resource expenditure, no requirement to remove winner replay before complete publication parity.

## Detailed implementation contract

### Why coordinator-level transactions are needed

The current coordinator owns a type inference session plus an Rc<RefCell<RecordRowSolver<InferenceTerm>>>; the session uses a Weak link to that row solver. Its fork explicitly detaches both. A type-only snapshot would therefore not preserve speculation isolation. The [row solver](../../../../telos-semantic/src/types/row_solver.rs#L218-L285) already has RowSolverRollback, begin/commit/rollback_transaction and nested merge behavior. It journals substitutions, allocation lengths and lacks additions. Those methods are private and operation-scoped; assess how to compose them with a coordinator checkpoint rather than assume a public nested checkpoint API exists.

The confirmed contextual variant caller obtains inherited expression identities and rejects only definitive diagnostics without a blocked/terminal condition. This is broader than solving a single type relation. The first transaction slice must preserve the existing CheckingContext isolation; it replaces inherited solver copying, not every context clone.

### Patch A — mutation inventory and isolation model

| Owner | State requiring disposition |
|---|---|
| Type inference | Slots, parent/representative links, support, bounds, substitutions, watchers, frames and counters |
| Constraint work | Stable constraints, required premises, residual obligations, lexically proven constraints, active constraint index |
| Scheduling | Dirty constraint/edge membership and queues, dirty term/bound sets, queued/pending row equations |
| Row inference | Next var, allocation list, substitutions, lacks vector and index, nested rollback |
| Coordinator | Row variable frame ownership, row parameter bindings, type-to-row weak link |
| Checker context | Local facts, staged call products, deferred static definitions, diagnostics, proof dependencies |
| Shared authority | Store interning, dependency observation, cancellation, budget and operational terminals |

For every mutation identify whether it is append/truncate, overwrite/restore, insert/remove, queue push/pop or derived reconstruction. Test that the full solver state after rollback equals its pre-checkpoint state modulo explicitly monotonic canonical allocations and consumed resources. Do not compare only substitutions.

### Patch B — coordinated checkpoint protocol

```rust
struct Checkpoint {
    owner: InferenceContextId,
    generation: SolverGeneration,
    type_undo_offset: usize,
    row_undo_offset: usize,
    allocations: AllocationWatermarks,
}
enum SpeculationExit<T> {
    Result(T),
    Terminal(AnalysisControlTerminal),
}
```

Checkpoints are stack-disciplined. A nested commit folds its undo history into its parent so outer rollback restores the original state; the outermost successful commit discards undo records. Rollback applies inverse operations in reverse order before truncating IDs whose references they might contain. Reuse a coordinator-scoped RAII guard or equivalent guaranteed cleanup across early returns; the design must respect RefCell borrowing and avoid reentrant mutable borrows. Rollback itself cannot consume a fresh semantic budget or fail partway.

Union-find path compression mutates state even on reads. Either journal every compressed parent or temporarily use rollback-friendly noncompressing lookup with union-by-rank/size. Keep existing support/provenance merge semantics; do not choose representatives by arbitrary HashMap order.

### Patch C — resource and publication partition

A rejected candidate's constraints, row changes, diagnostics, expression facts and staged publication do not survive. Observed search dependencies remain according to the existing caller contract, including negative dependencies needed to invalidate a selection. A cancellation or exhausted shared budget remains terminal and cannot disappear after rollback. Canonical interning may remain monotonic only for values that do not contain retired inference-local IDs; verify term conversion/materialization paths rather than assume all TypeId values are safe.

Initially retain the existing live winner check. To avoid it later requires a certified result with complete publication, not merely a vector of constraints. A solver delta is replayable only against the same checkpoint generation, frame context, expected types, dependencies and flow facts. For stale or incomplete deltas, recheck through the current authoritative path.

### Patch D — adoption and scaling

Start with the known contextual-variant caller, using the existing detached fork as a reference. Compare candidate result, inherited solver before/after, terminal, dependency set and diagnostics; then measure copied entries versus journal entries. Do not generalize to flow probes or ordinary calls until their mutation/publication boundary is independently verified. Work that merely clones smaller objects but still copies all inherited slots is partial.

| Failure fixture | Required behavior |
|---|---|
| Outer snapshot, inner commit, outer rollback | Original type and row state restored |
| Merge representatives and compress parents | No stale parent or watcher |
| Row extension plus lacks conflict | Lacks index and variable IDs restored |
| Rejected candidate then valid candidate | Second starts at identical logical state |
| Candidate introduces contextual diagnostics | No leaked rejected diagnostics |
| Cancellation at each mutation boundary | Shared terminal preserved; solver restored |
| Candidate order permutation | Same normative ambiguity/selection |

Measure fixed mutations with inherited solver size N = 16, 128, 1024 and a realistic upper range. Count total context clones separately from coordinator clones. Target proportional journal work; report nested depth, journal peak, retained capacity and rollback CPU. Qualification must demonstrate a production caller benefit, not only a synthetic rollback microbenchmark.

## Verification and acceptance

- [ ] Nested checkpoint, merge, row lacks, failed-then-successful probe, ambiguity, reordered candidates, cancellation at mutation boundaries and frame lifetime tests agree with fork reference.
- [ ] No speculative facts leak; exact terminal and dependency observations retained; allocated local IDs never escape.
- [ ] Fixed candidate-local mutations with growing inherited state: checkpoint/rollback entries and allocation scale locally; record any remaining context copies.
- [ ] Measure actual production candidate workloads; do not claim ordinary calls benefit without caller evidence.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../plans/optimization/semantic/execution/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/checker/context.rs::run_candidate_probe and checker/inference.rs::InferenceCoordinator::fork still detach coordinator state. types/row_solver.rs has a rollback journal for row transactions.

A row journal is not a whole-coordinator transaction. Inventory all mutable state, bound nested rollback and preserve winner publication before replacing forks. No tests or builds were run for this review.
