# Decisions

## D1 — Preserve the existing SemanticDb architecture

**Decision:** optimize within the current query/fingerprint/dependency model. Do not introduce a second incremental engine.

Reason: query granularity, dependency fingerprints, reverse indexing, early cut-off, transactionality, immutable snapshots and persisted evidence are already strong and correctness-oriented.

## D2 — Use scoped caches before revision-global caches

Relation, substitution and normalization memoization should begin at semantic-query or checker-session scope. This avoids difficult revision invalidation and bounds memory naturally. Promote a cache to session scope only after measured repeated cross-query work justifies the additional authority key.

## D3 — Dense IDs get dense storage

`InferVarId`, future `ConstraintId`, and eventually internal `QueryId` are numeric arena identities. Prefer indexed vectors/slot tables and compact small vectors over hash maps keyed by those IDs.

## D4 — Worklists replace repeated fixed-point full scans

The inference solver should converge because changed facts enqueue affected constraints, not because every round rescans every constraint. Iteration caps remain as safety/budget mechanisms, not as the scheduling algorithm.

## D5 — Cycle detection and relation memoization are distinct semantics but one context

The relation context should represent an `InProgress` state for recursive-cycle detection and completed `Proven/Refuted/StableBlocked` results for reuse. Cancellation, budget exhaustion and transient failure must not become reusable proofs.

## D6 — Canonical types are traversed by view, not by cloning recursive data

Do not abandon canonical interning. Reduce lookup/traversal allocation by borrowed views, compact children access, scratch reuse and changed-child reconstruction.

## D7 — Transactional row solving uses an undo log, not whole-state cloning

Speculative row unification should checkpoint mutable state and roll back changed entries on failure. Correct atomic behavior is mandatory.

## D8 — Snapshot publication becomes persistent-root based

The existing eight full map materializations are transitional. The target ordinary edit path must share unchanged roots by pointer identity and replace only changed shards/maps.

## D9 — Lowering is an incremental product graph

Semantic reuse is insufficient if every semantic edit triggers whole runtime projection. Runtime root sets, call environments, callable/module lowering and executable module products should gain stable fingerprints and reuse boundaries.

## D10 — Persistence follows proof authority

Do not mark body/proof/dispatch products cross-process persistent merely because they serialize. First record all world-sensitive dependencies (candidate catalog, hierarchy, surfaces, producer/schema authority, etc.); then allow revalidation.

## D11 — Determinism is a hard constraint on parallelism

Canonical type IDs, stable artifact identities, diagnostics and serialized output must remain deterministic. Parallel semantic execution must not race canonical-store insertion in a way that makes stable output depend on scheduling.

## D12 — Measurement precedes representation-wide rewrites

Before replacing the semantic DB's B-tree query graph with dense IDs, measure graph memory, key comparison/cloning cost and query count distribution. SCO-013 is intentionally P2.
