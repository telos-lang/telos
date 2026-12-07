# opt.semantic.candidate-transaction — Replace detached inference forks with rollback-local speculation

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **3 of 10** (architectural importance; execution order in plan)  
Priority: **P0**  
Estimated effort: **L**  
Expected benefit: **High when inherited solver size and speculative frequency are material**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../../plans/semantic-execution-optimization/README.md)  
Dependencies / activation: SCN-001 baseline; opt.semantic.inference-edge-worklist; verify production caller census.

## Existing ownership

- [SCO-005-row-solver-transaction-journal](../../closed/semantic-compilation-optimization/SCO-005-row-solver-transaction-journal.md)
- [SBUD-006-inference-relation-projection-proof-work](../../open/semantic-analysis-budget-optimization/SBUD-006-inference-relation-projection-proof-work.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

`run_candidate_probe` forks inherited coordinators; `InferenceCoordinator::fork` clones types, row solver and frame maps. Contextual variant interpretation is a confirmed production caller; frequency in ordinary call paths remains to be measured. Existing row transaction machinery is a precedent, not a whole-coordinator checkpoint.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/checker/context.rs#L2538-L2556`](../../../../../telos-semantic/src/checker/context.rs#L2538-L2556)
- [`telos-semantic/src/checker/inference.rs#L6265-L6280`](../../../../../telos-semantic/src/checker/inference.rs#L6265-L6280)
- [`telos-semantic/src/checker/expression.rs#L6166-L6225`](../../../../../telos-semantic/src/checker/expression.rs#L6166-L6225)
- [`telos-semantic/src/types/row_solver.rs`](../../../../../telos-semantic/src/types/row_solver.rs)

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

## Verification and acceptance

- [ ] Nested checkpoint, merge, row lacks, failed-then-successful probe, ambiguity, reordered candidates, cancellation at mutation boundaries and frame lifetime tests agree with fork reference.
- [ ] No speculative facts leak; exact terminal and dependency observations retained; allocated local IDs never escape.
- [ ] Fixed candidate-local mutations with growing inherited state: checkpoint/rollback entries and allocation scale locally; record any remaining context copies.
- [ ] Measure actual production candidate workloads; do not claim ordinary calls benefit without caller evidence.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
