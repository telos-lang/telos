---
ticket_code: T0141
---

# opt.semantic.inference-edge-worklist — Schedule subtype edges from variable-local changes

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/checker/inference.rs::enqueue_outgoing_edges, enqueue_incoming_edges and propagate_subtype_edges implement directional scheduling.

**Remaining** Check directional scheduling across representative merges, forks and rollback against the reference solver. Measure disconnected graph visits and release scaling with terminal parity.

**Recorded evidence** [Historical focused record](../../logs/opt/2026-12-07-semantic-inference-edge-worklist.md) covers the scoped implementation. Its results were not rerun during this review.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority rank: **2 of 10** (architectural importance; execution order in plan)  
Priority: **P0**  
Estimated effort: **M**  
Expected benefit: **High structural confidence; package impact unmeasured**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../plans/optimization/semantic/execution/README.md)<br>
Dependencies / activation: opt.compile.qualification-baseline baseline; precedes candidate transaction journal.

## Existing ownership

- [opt.semantic.inference-worklist-solver](../closed/opt.semantic.inference-worklist-solver.md)
- [opt.semantic.dense-inference-variable-storage](../closed/opt.semantic.dense-inference-variable-storage.md)
- [opt.semantic.inference-provenance-local-merge](opt.semantic.inference-provenance-local-merge.md)
- [opt.semantic.inference-relation-projection-proof-work](opt.semantic.inference-relation-projection-proof-work.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

The 2026-12-07 slice added stable edge IDs, representative adjacency, directional dirty scheduling, and constant-time deduplication. Whole-edge scheduling is implemented; bound-delta cursors are deferred, and queue rollback/fork integration and release qualification remain.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/checker/inference.rs#L2855-L2960`](../../../../telos-semantic/src/checker/inference.rs#L2855-L2960)
- [`telos-semantic/src/checker/inference.rs#L3656-L3745`](../../../../telos-semantic/src/checker/inference.rs#L3656-L3745)
- [`telos-semantic/src/checker/inference.rs#L5433`](../../../../telos-semantic/src/checker/inference.rs#L5433)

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

## Detailed implementation contract

### Current solver topology and residual complexity

[InferenceSession](../../../../telos-semantic/src/checker/inference.rs#L698-L754) owns slots, constraints, required premises, subtype edges, frames, row equations, residual obligations and the existing dirty constraint/variable/bound queues. The edge loop is an additional global pass inside that scheduler. A new bound sets the coarse flag even if the changed variable belongs to an independent component; the next pass clones every edge and may clone both endpoint bound lists. For E edges and R dirty rounds this introduces an O(R * E) traversal floor before any actual relation or bound work.

Do not remove the existing dirty constraint worklist. Introduce an edge lane in the same fixed-point engine, and establish how every semantic mutation notifies all dependent lanes. Keep stable source origins even when multiple constraints induce equivalent edges.

### Patch A — scheduler seam and stable edges

```rust
struct EdgeId(u32);
struct EdgeAdjacency {
    incoming: SmallVec<[EdgeId; 4]>,
    outgoing: SmallVec<[EdgeId; 4]>,
}
struct EdgeSchedule {
    edges: Vec<InferenceSubtypeEdge>,
    adjacency: Vec<EdgeAdjacency>,
    queue: VecDeque<EdgeId>,
    in_queue: Vec<bool>,
}
```

Use the existing edge payload rather than duplicate it. Choose stable IDs tied to the owning inference session; if entries are retired, avoid shifting IDs that appear in adjacency and queued work. Keep a deterministic processing order for newly scheduled IDs. In the first slice, schedule a whole affected edge, not a per-bound cursor; this isolates the scheduling change from bound-delta semantics.

### Patch B — mutation-to-notification table

| Mutation | Edge notifications | Other obligations |
|---|---|---|
| New edge alpha <: beta | New edge once | Watchers and origin installed |
| New lower bound(alpha) | Outgoing(alpha) | Existing dirty_bound_vars and term watchers |
| New upper bound(beta) | Incoming(beta) | Existing reconciliation |
| Solved variable | Both incident directions | Reconcile concrete subtype relation |
| Representative merge | Union affected adjacency, repair endpoints, enqueue | Retire self edges without dropping provenance |
| Bound list replaced/normalized | All dependent edges for affected direction | Invalidate any delta cursor |
| Rollback or fork | Restore or clone exact queue and membership | Local identities and row weak link remain valid |

Use canonical representative lookup at evaluation time. Stale IDs in adjacency must be filtered or repaired by a documented policy; ensure this does not create unbounded duplicate scans. On merges, the smaller-to-larger adjacency heuristic is acceptable only if provenance and deterministic results remain invariant.

### Patch C — edge evaluation and bound deltas

Preserve the current four endpoint cases: both solved invokes controlled relation; sub solved adds lower to sup; sup solved adds upper to sub; neither solved propagates lower forward and upper backward. A proven mismatch uses the existing failure construction and source origin. No dynamic/blocked/terminal conversion to a definitive mismatch is permitted.

Once the edge queue is correct, optionally add per-edge consumed lower/upper generations or cursors. Append-only lists can be read from the last consumed position; a representative merge, replacement or rollback invalidates the relevant cursor. A cursor is an optimization of propagation, not proof that the edge is valid. If borrowing the solver and endpoint slices requires temporary copying, restrict it to the actual affected edge or delta; do not clone the entire graph.

```text
while any semantic work is dirty:
    consume one/fair batch of dirty constraints
    consume dirty subtype edges
    reconcile dirty bounds/variables and pending row equations
    enqueue all newly affected work
    check caller cancellation and resource control
return only when every required lane is quiescent
```

The exact phase ordering must follow the present solver semantics and fairness. Record whether order changes diagnostic selection or support provenance. Preserve termination, including SCCs, duplicate edges, self-edges and cyclic row/type obligations.

### Patch D — mutation and observability integration

Audit all direct slot mutations in inference.rs, not only add_lower_bound/add_upper_bound. Any direct substitution, slot merge, repair or normalization path that used the global flag needs an equivalent notification. Add debug invariants for adjacency endpoints and queued membership; a test-only exhaustive reference scan after quiescence may detect missed work. Do not retain such a scan on the production success path.

Track edge insertions, queue pushes/dedup skips, evaluations, unchanged evaluations, bound elements read/copied, useful propagations and maximum queue length. Existing constraint counters are not sufficient to prove edge locality. Coordinate stable edge mutation semantics with the later candidate transaction journal.

### Verification matrix

| Shape | Key assertion |
|---|---|
| Chain, diamond | Same transitive bounds and selected substitution |
| Independent components | Updating one after initial solve visits no other component |
| Duplicate and cyclic edges | No starvation or uncontrolled queue growth |
| Alias merge after scheduling | Canonical endpoints and no lost obligations |
| Solved/unsolved combinations | Correct direction and definitive relation outcome |
| Contradictory bounds | Same substantive failure and provenance |
| Fork and nested row solve | No cross-session scheduler alias |
| Cancellation / resource grant | Terminal preserved, no false convergence |

Scale independent components geometrically, keep the mutated component fixed, report edge evaluations after initialization separately. Include graph construction time and memory overhead, not just hot propagation. The acceptance claim is elimination of unrelated visits; end-to-end speedup remains a measured result.

## Verification and acceptance

- [ ] Reference solver agrees on chain, diamond, disconnected components, cycles, duplicates, solved/unsolved directions, conflicting bounds, aliases and support/provenance.
- [ ] Growing disconnected components at fixed affected graph leaves unrelated edge visits zero after initialization; no whole-edge clone in normal propagation.
- [ ] Cancellation and budget terminal parity under agreed accounting, no queue starvation or false convergence; deterministic diagnostics and constraint origins.
- [ ] Matched release Numbers/Weave/Universe and synthetic scaling evidence with no material regression on small graphs.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../plans/optimization/semantic/execution/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
