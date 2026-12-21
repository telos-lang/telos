# Decisions

These decisions are implementation constraints for this planning workspace. Language semantics remain owned by `docs/spec/`.

## D1 — Keep SemanticDb; optimize its hot representation and transaction mechanics

The current database already has the right semantic architecture: fine query identities, dependency fingerprints, reverse dependencies, red/green reuse, current-revision validation, and rollback. opt.semantic.compact-query-id-dependency-graph/opt.semantic.semantic-db-transaction-delta-journal may change internal representation and journaling, but no second incremental engine should be introduced.

## D2 — Instrument before claiming structural wins

opt.runtime.allocation-and-memory-observability is P0-0. Existing counters are reused and extended. Every optimization ticket must have a counter or deterministic structural assertion that demonstrates the intended work disappeared.

Wall time is secondary evidence because it is noisier and can hide work migration.

## D3 — Dense IDs use indexed state

`InferVarId`, `ConstraintId`, row-variable IDs, and potentially local `QueryId` are arena-like identities. Dense, query-local state should prefer indexed vectors/slots and epoch markers over HashMaps keyed by those IDs.

This does **not** imply replacing sparse provenance maps whose key domain is genuinely composite.

## D4 — Inference convergence is event-driven

The solver should terminate a propagation phase because its dirty queue is empty, not because another full scan returned `changed == false`.

Existing budget/cancellation semantics remain. Budget accounting should follow actual constraint/solver work after the scheduler changes.

## D5 — Watcher registration happens at constraint creation or explicit indexing, not only after successful evaluation

The current `variable_constraint_indices` is populated during propagation after evaluating a constraint. It is useful diagnostic provenance, but it is not sufficient as-is for a complete scheduler watcher graph.

opt.semantic.inference-worklist-solver must explicitly index all variables a new constraint observes when the constraint is inserted, or run a deterministic one-time indexing phase before queue execution.

## D6 — Relation memoization initially caches only definitive outcomes

Initial `RelationContext` result memoization should cache:

- `Proven`;
- `Refuted`.

It should use `InProgress` internally for recursion-cycle detection.

Do **not** initially memoize:

- `Blocked`;
- `DynamicBoundary`;
- `Cancelled`;
- `BudgetExceeded`;
- `InternalFailure`.

Some blocked/dynamic outcomes may later prove cacheable under a stronger key, but the first patch should optimize obvious duplicate canonical proof work without expanding semantic risk.

## D7 — Query-local caches precede revision-global caches

Relation, substitution, projection, and normalization memoization starts in checker/query-local scratch. This gives trivial invalidation and bounded lifetime. Promotion to retained-session caches requires measured cross-query duplication and explicit semantic epochs/fingerprints.

## D8 — Canonical type traversal is view-based, not clone-based

Canonical interning remains central. Relation/substitution code should borrow or copy only canonical child IDs/compact metadata needed for recursion and reconstruct only when a child actually changes.

Unsafe pointer-based borrowing is not an accepted default solution.

## D9 — Row transactional state matches the actual solver

The audited row solver owns:

- `next_var`;
- `allocated`;
- `substitutions`;
- `lacks`.

The rollback design must journal those actual mutations. Do not add union-find parent/rank infrastructure merely because it is common in other row solvers.

If later row alias representation changes, update the journal design then.

## D10 — Inference provenance must not require global rekeying on union

The current alias merge rebuilds complete `bound_origins` and `bound_roles` maps to replace one representative ID. opt.semantic.inference-provenance-local-merge should change provenance ownership/indexing so merging two inference representatives costs proportional to their local provenance, not all inference provenance.

## D11 — Snapshot “8 materializations” is an estimate, not a named-root inventory

The hard-coded `+= 8` is an observational placeholder. opt.semantic.persistent-snapshot-roots must first replace it with actual named counters or directly measured materialization events. Do not create architecture around an unverified assumption that exactly eight specific roots exist.

## D12 — Lowering becomes an incremental product graph

Semantic reuse is incomplete if a local edit relowers all runtime modules. Stable module-level lowering input fingerprints are the first target; callable-level lowering products are added only where module-level reuse is insufficient.

## D13 — Persistence follows explicit world authority

`CallableBody`, `GenericConformance`, dispatch and checked static bodies are OpenWorld today. Moving them to persisted value reuse requires complete, validated dependency/evidence closure. Negative proofs require candidate-universe authority.

## D14 — QueryId is process-local unless explicitly canonicalized

If opt.semantic.compact-query-id-dependency-graph interns rich `QueryKey` into compact `QueryId`, the integer ID is an implementation detail. Persistence/debugging must round-trip through typed QueryKey and deterministic ordering.

## D15 — Parallelism is last-mile latency optimization

Parallelism comes after work removal. First target immutable-input stages such as independent module lowering. Do not put one mutex around TypeStore and call the system parallel.

Any worker design must preserve deterministic artifacts, cancellation atomicity, and a bounded memory envelope.
