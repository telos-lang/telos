# G3 Tranche A — general algebraic owner acquisition and exact dependency replay

**Checkout:** `feat/const-data` @ `c444b3e76` (existing dirty worktree preserved; nothing staged or committed).
**Disposition:** R1–R5 complete; Gate A passed. General algebraic (`data` + `enum`) product acquisition is now integrated into the signature dependency graph (`TypeSignatureDependencyNode::Algebraic`), with exact current-product dependency recording and pending-owner guard.

## Affected files

- `telos-semantic/src/session.rs`:
  - Added `TypeSignatureDependencyNode::Algebraic(DeclarationId)`, `signature_node_module`, `declaration_signature_source_fingerprints`, `signature_algebraic_work`, and unified `signature_node_is_ready`.
  - Added `algebraic_formation_annotations`, `annotation_contains_inhabitance_observation`, and `collect_observed_algebraic_owners` (distinguishing weak nominal references from strong `At`/`Element`/subscript inhabitance observations + transitive nominal reach, and keeping `ExactEnumCase` on its existing `relax_pending_enum_wait` path).
  - Handled `Algebraic` cycle detection under D2 (direct observation cycles emit `DiagnosticCode::TypeSignatureCycle`; reach-only cycles stay unresolved without diagnostic).
  - Unified `data_semantics` initialization with `enum_semantics` before the signature worklist loop; discarded stale `DataDeclaration` / `EnumDeclaration` DB entries for work, removed, and algebraic-work declarations; resolved `Data` generic headers (`pending_data_headers`) and `pending_algebraics` inside the worklist loop; retired `early_data_shape_is_independent` and the `early_data_semantics` block.
  - Added `pending_alias_shells` revalidation of unchanged alias dependencies (`Sel`) when an affected alias (`Applied`) is republished cross-module.
  - Re-enabled re-resolution of `Class` generic headers in `generic_header_work` even when a prior `generic_signature` was retained.
- `telos-semantic/src/resolver.rs`, `telos-semantic/src/types/annotation.rs`, `telos-semantic/src/types/projection.rs`, `telos-semantic/src/types/tuple_calculus.rs`, `telos-semantic/src/checker/context.rs`, `telos-semantic/src/checker/coverage/inhabitation.rs`:
  - Added `observe_missing_inhabitance_owner` / `pending_algebraic_owners` guard on `LinkedTypeResolver` (tripping `debug_assert!` if any non-cyclic pending source algebraic owner is observed before its product is published).
  - Added `invalid_data` guard in `check_exact_inhabitation` so incomplete/invalid data products remain `Unknown` rather than witnessing `Empty`/`Never`.
  - Added scoped `begin_inhabitance_observation` / `take_inhabitance_observations` on `LinkedTypeResolver` and recorded `DataDeclaration` / `EnumDeclaration` edges on `StaticDefinition`, `TypeMemberDeclaration`, `DataDeclaration`, `EnumDeclaration`, and `TraitHeader`.
- `telos-semantic/src/db/query.rs`, `telos-semantic/src/data_semantics.rs`, `telos-semantic/src/enum_semantics.rs`:
  - Added `*_with_dependencies` query entry points and `remove_declaration` helpers.
- `telos-semantic/tests/semantic/incremental/algebraic_owner_scheduling.rs`, `telos-semantic/tests/semantic/incremental/mod.rs`, `telos-semantic/tests/semantic/integration/type_member_closure.rs`:
  - Added R1 characterization and R4/R5 qualification tests (6 tests).

## Verification (Gate A)

All commands run serially with `RUST_MIN_STACK=16777216`, `RUSTFLAGS=''`, `-j 2`:
- `cargo test -p telos-semantic --test semantic algebraic_owner_scheduling -j 2`: 6 passed, 0 failed.
- `cargo test -p telos-semantic --test semantic stable_tuple_g3 -j 2`: 8 passed, 0 failed.
- `cargo test -p telos-semantic --test semantic type_member -j 2`: 86 passed, 0 failed.
- `cargo test -p telos-semantic --test semantic semantic::incremental::adts -j 2`: 16 passed, 0 failed, 2 ignored (existing gated tests).
- `cargo test -p telos-semantic --test semantic generated_ -j 2`: 9 passed, 0 failed.
- `cargo test -p telos-semantic --test semantic editing_consumer_preserves_unchanged_provider_data_capability -j 2`: 1 passed, 0 failed.
- `cargo test -p telos-semantic --test semantic changing_data_capability_rechecks_unchanged_construction -j 2`: 1 passed, 0 failed.
- `cargo test -p telos-semantic --lib coverage -j 2`: 14 passed, 0 failed.
- `cargo test -p telos-semantic --lib stable_tuple_calculus -j 2`: 5 passed, 0 failed.

## Remaining G3 work (Tranches B and C)

- Tranche B (R6–R7): G2b open kinded specialization (`OpenTypePack` / `OpenLabeledTypePack` producers and call-site audit) and remaining strict inhabitance consumers / unsupported domains.
- Tranche C (R8–R11): Source-denied package qualification, full G3 source acceptance fixtures, end-to-end performance/budget qualification, and final certification record.
