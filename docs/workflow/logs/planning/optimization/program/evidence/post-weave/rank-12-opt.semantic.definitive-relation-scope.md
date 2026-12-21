# Rank 12 — opt.semantic.definitive-relation-scope: Scoped Relation-Check Memoization

- **Ticket:** `opt.semantic.definitive-relation-scope` (`docs/workflow/plans/optimization/compiler/coordination/`)
- **Status:** `IMPLEMENTED / FOCUSED_TESTED`
- **Verified on:** `feat/const-data` (`7c441349ce+`)

## What Changed
1. Added monotonic `variance_epoch: u64` on `TypeStore` (`telos-semantic/src/types/store.rs`), incremented when family/declared-variance state changes.
2. Added `RelationAuthorityKey` (`store_id`, `variance_epoch`, `hierarchy_epoch`), `DefinitiveRelationKey`, `DefinitiveRelationEntry<E>`, and `ScopedRelationCache<E>` plus `check_subtype_bounded_with_cache` in `telos-semantic/src/types/relation.rs`.
3. Wired `CheckerControl::relation_cache` (`Rc<RefCell<ScopedRelationCache<Box<[SemanticDependency]>>>>`) into `CheckingContext::check_subtype_with_control` and `check_subtype_with_generic_evidence` (`telos-semantic/src/checker/context.rs`) with exact `SemanticDependency` capture on cache miss and replay on cache hit.

## Verification
- `RUSTFLAGS='' cargo test -p telos-semantic --lib types::relation` -> **38 passed, 0 failed**.
