# Rank 2 — SCN-018 / SCO-009: Historical Type-Parameter Semantic Identity Index

- **Tickets:** [SCN-018](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/tasks/closed/semantic-compilation-next-wave/SCN-018-historical-binder-index.md), [SCO-009](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/tasks/closed/semantic-compilation-optimization/SCO-009-type-parameter-history-index.md)
- **Status:** Implemented & Verified

## What Changed

1. **Shared canonical semantic projection & borrowed lookup ([store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/store.rs#L570-L660)):**
   - Defined `TypeParameterSemanticKey` and `TypeParameterSemanticLookup` (zero-clone borrowed lookup over `PersistentHashMapOverlay`) sharing `parameter_semantic_key_parts` with `same_parameter_semantics` (deliberately excluding `source`).
2. **Frozen prefix + persistent CoW overlay index ([store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/store.rs#L1030-L1065), [artifact.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/artifact.rs#L4755-L4795)):**
   - Added `FrozenTypeStorePrefix::parameter_history_to_id` (sorted by `(semantic_key, id)`, queried via `partition_point`, allocated through `AllocationBudget` at import time).
   - Added `TypeStore::parameter_history_to_id: PersistentHashMapOverlay<TypeParameterSemanticKey, TypeParameterId>` preserving O(1) `fork_from_baseline` / CoW rollback.
   - Replaced the global `(0..self.parameter_count() as u32)` linear scan in `intern_type_parameter` with O(log N) frozen lookup followed by O(1) overlay lookup (`0` unrelated-owner binders visited).

## Verification

Command:
```sh
RUSTFLAGS='' cargo test -p telos-semantic --lib types::store::tests && RUSTFLAGS='' cargo test -p telos-semantic --lib types::artifact::tests::frozen_parameter
```
Result: **14/14** tests in `types::store::tests` passed (including `reinterning_a_historical_parameter_meaning_reselects_its_binder` and `type_parameter_value_classifier_participates_in_semantic_identity`).
