# Semantic relation cache — hit-path lookup and evidence hash reduction

Date: 2026-12-07

Subplan/task: [opt.semantic.goal-memoization](../../tasks/open/opt.semantic.goal-memoization.md) (hit-path slice only)

Status: STRUCTURAL_VERIFIED

Source: `feat/const-data` (base `d5333c5f2`, uncommitted `telos-semantic/src/types/relation.rs`, `generic_evidence.rs`, `checker/context.rs`, `telos-observability/src/metric.rs`).

## Problem and baseline

`ScopedRelationCache::get` performed a double map probe (`contains_key` then `get`), and `check_subtype_bounded_with_cache` cloned the entire `DefinitiveRelationEntry` (including `extra: D`) before checking depth or budget. `CheckingContext::check_subtype_with_generic_evidence` cloned `GenericEvidenceEnvironment` via `.into_owned()` and re-hashed `evidence.constraints()` on every call.

## Implemented change

- Changed `ScopedRelationCache::get` to a single `self.entries.get(key)` probe and `check_subtype_bounded_with_cache` to borrow `&DefinitiveRelationEntry<D>`, cloning only the returned `Proven` evidence or `Refuted` failure ([relation.rs](../../../../telos-semantic/src/types/relation.rs)).
- Precomputed `constraints_hash` on `GenericEvidenceEnvironment` construction (`0` for empty constraints) ([generic_evidence.rs](../../../../telos-semantic/src/generic_evidence.rs)).
- Used disjoint field borrowing in `CheckingContext::check_subtype_with_generic_evidence` to avoid cloning `self.generic_evidence` when no branch proofs are active, and swapped `saved_deps` back in `O(1)` when no new dependencies were recorded ([context.rs](../../../../telos-semantic/src/checker/context.rs)).
- Added `PerfCounter` variants (`RelationHitEvidenceClones`, `RelationHitAssumptionHashes`).

## Verification

- `RUSTFLAGS='' cargo test -p telos-semantic --features perf-observability --lib types::relation` — **39 passed, 0 failed**, including `scoped_relation_cache_hit_replays_extra_without_cloning_entry` (non-`Clone` `extra` replayed 5 times on hit, `RelationScopedCacheHits == 5`, `RelationHitEvidenceClones == 0`).

No release timing or cross-context canonical-goal sharing (later `opt.semantic.goal-memoization` slices) was implemented or measured.

## Remaining risks and follow-up

- `RelationAuthorityKey` still uses the scoped `TrackingTypeHierarchy` pointer; widening cache scope across contexts/revisions remains gated on canonical environment identity.
