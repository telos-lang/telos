# opt.semantic.inference-edge-worklist — Schedule subtype edges from variable-local changes

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **2 of 10** (architectural importance; execution order in plan)  
Priority: **P0**  
Estimated effort: **M**  
Expected benefit: **High structural confidence; package impact unmeasured**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../../plans/semantic-execution-optimization/README.md)  
Dependencies / activation: SCN-001 baseline; precedes candidate transaction journal.

## Existing ownership

- [SCO-001-inference-worklist-solver](../../closed/semantic-compilation-optimization/SCO-001-inference-worklist-solver.md)
- [SCO-002-dense-inference-variable-storage](../../closed/semantic-compilation-optimization/SCO-002-dense-inference-variable-storage.md)
- [SCO-017-inference-provenance-local-merge](../../open/semantic-compilation-optimization/SCO-017-inference-provenance-local-merge.md)
- [SBUD-006-inference-relation-projection-proof-work](../../open/semantic-analysis-budget-optimization/SBUD-006-inference-relation-projection-proof-work.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

Dirty constraints and dense VarSlot storage are already present. `propagate_subtype_edges` still clones the whole edge vector and visits all edges when `subtype_edges_dirty` is set. Unsolved edge propagation also clones lower/upper bounds. Both bound insertions set the global flag.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/checker/inference.rs#L2855-L2960`](../../../../../telos-semantic/src/checker/inference.rs#L2855-L2960)
- [`telos-semantic/src/checker/inference.rs#L3656-L3745`](../../../../../telos-semantic/src/checker/inference.rs#L3656-L3745)
- [`telos-semantic/src/checker/inference.rs#L5433`](../../../../../telos-semantic/src/checker/inference.rs#L5433)

## Required target

Keep one inference scheduler; introduce stable edge identities, representative-local adjacency and directional dirty notifications. Work scales with incident affected edges and propagated bound deltas, not all edges per wave.

## Implementation sequence

1. Census all edge creation, bound insertion, variable binding, representative merging, normalization, fork/recovery and provenance mutation sites. Record baseline edge visits, copied edge/bound entries, unique edge evaluations and no-change visits.
2. Add dense EdgeId storage and incoming/outgoing adjacency per representative; deduplicate queue entries. Preserve original insertion/provenance identity and deterministic traversal order. Do not duplicate constraint watchers.
3. For alpha <: beta, lower-bound changes on alpha schedule outgoing edges and upper-bound changes on beta schedule incoming edges; solved endpoint schedules incident edges. New edges schedule themselves. Keep existing dirty bound reconciliation and constraint watchers consistent.
4. On representative merge, repair adjacency and canonical endpoint lookup, retire self-edges as appropriate, requeue affected edges and preserve provenance. Start with rechecking an affected edge's bounds; add revision/cursor deltas only where append-only behavior is proven, reset on merge/rollback.
5. Replace global dirty flag/clone on ordinary propagation. Use existing CheckerControl cancellation, step and SCC accounting; ensure all queues participate in convergence. Keep terminal outcomes distinct from failed relations.
6. Verify fork/reset behavior before transactional solver work; document edge queue mutations as part of future undo inventory.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

Do not replace the already-landed constraint worklist or introduce global proof caching in this ticket.

## Verification and acceptance

- [ ] Reference solver agrees on chain, diamond, disconnected components, cycles, duplicates, solved/unsolved directions, conflicting bounds, aliases and support/provenance.
- [ ] Growing disconnected components at fixed affected graph leaves unrelated edge visits zero after initialization; no whole-edge clone in normal propagation.
- [ ] Cancellation and budget terminal parity under agreed accounting, no queue starvation or false convergence; deterministic diagnostics and constraint origins.
- [ ] Matched release Numbers/Weave/Universe and synthetic scaling evidence with no material regression on small graphs.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
