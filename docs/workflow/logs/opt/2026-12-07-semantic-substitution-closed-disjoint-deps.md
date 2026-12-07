# Semantic type substitution — closed and disjoint free-dependency fast path

Date: 2026-12-07

Subplan/task: [opt.semantic.substitution-deps](../../tasks/open/opt.semantic.substitution-deps.md) (closed/disjoint slice only)

Status: STRUCTURAL_VERIFIED

Source: `feat/const-data` (base `d5333c5f2`, uncommitted `telos-semantic/src/types/store.rs`, `types/substitution.rs`, `telos-observability/src/metric.rs`).

## Problem and baseline

After leaf checks, `TypeSubstitution::apply_with_arena_memo` cloned `store.get(ty).clone()` and recursively traversed non-leaf subtrees even when no parameter in the subtree appeared in the substitution domain.

## Implemented change

- Added `FreeTypeDeps` (`Closed`, `Params(Arc<[TypeParameterId]>)`, `Unknown`) and `free_type_deps(&mut self, ty: TypeId)` memoized in `TypeStore::free_type_deps_cache` ([store.rs](../../../../telos-semantic/src/types/store.rs)).
- Certified `Parameter`, leaf forms, `ExactCase`, `Union`, `Intersection`, `Applied` (non-row arguments), and `Tuple` (none/typed remainders); all other forms default to `Unknown`.
- Added early exit in pure `TypeSubstitution::apply_with_arena_memo` when `free_type_deps` is `Closed` or disjoint from `bindings`/`value_bindings` ([substitution.rs](../../../../telos-semantic/src/types/substitution.rs)). Checked `try_apply` validation was left untouched.
- Added `PerfCounter` variants (`TypeSubstitutionSummaryHits`, `TypeSubstitutionSummaryComputations`).

## Verification

- `RUSTFLAGS='' CARGO_INCREMENTAL=0 cargo test -p telos-semantic --features perf-observability --lib types::substitution` — **8 passed, 0 failed**, including `closed_and_disjoint_subtree_skips_traversal_after_summary` (closed subtree depth 4 vs 64 had identical `TypeSubstitutionNodesVisited <= 4` and summary hits `>= 2`).

No release timing or receiver-specialization cache (split follow-up slice) was implemented or measured.

## Remaining risks and follow-up

- `FreeTypeDeps` currently returns `Unknown` for `StaticApplication`, `Record`, `Pack`, `Lambda`, and projection forms; extending coverage requires per-form soundness verification.
- Receiver-specialization caching remains a separate follow-up with hierarchy/header authority.
