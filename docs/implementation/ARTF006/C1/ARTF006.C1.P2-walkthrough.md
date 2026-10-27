# ARTF006.C1.P2 Walkthrough — Runtime, Allocation, and Presentation Stabilization Closure

## Summary of Completed Work

Plan `ARTF006.C1.P2` addressed three stabilization issues identified following the consolidation of `ARTF006.C1.P1`:
1. Artifact-only generic realization failure where `ImaginaryFactory.makeImaginary(1)` evaluated to `Complex<Dynamic>` instead of `Complex<Int>`.
2. Semantic-import allocation drift where import-time fingerprint recomputation allocated unbudgeted bytes.
3. Warm/cold presentation divergence in `PresentationSectionV1` where enum variant sequence changed order between cold and warm builds.

All three issues have been resolved, verified against the live tree, and synchronized into the primary repository without disturbing user-modified files.

---

## Technical Details

### 1. Detached Callable Metadata and Runtime Type Environments

- **Root Cause:** Detached conformance methods had executable registrations but lacked exact runtime metadata associations. Furthermore, artifact template type recipes collapsed parameterized types into structural digests without owner encoding, causing parameter identity collisions in runtime type environments.
- **Resolution:**
  - Added `VM::bind_detached_callable_metadata` to register exact `StableCallableRef` metadata idempotently, reject conflicting method-object bindings, and validate selector identity (`phalcom-core/src/modules/materialize.rs`, `phalcom-core/src/artifact/materialize.rs`, `phalcom-core/src/compiler/lib/impl_decl.rs`).
  - Added `insert_if_consistent` to `MethodSemanticIndex` (`phalcom-core/src/typing/side_table.rs`).
  - Updated `SemanticPoolProjector::type_recipe` (`phalcom-core/src/artifact/semantic.rs`) to preserve parameter identity by structurally projecting template types while maintaining closed-type digest semantics.
- **Evidence (Gate G1):**
  - `generic_assumed_receiver_realizes_exact_complex_types` and `generic_assumed_receiver_realizes_exact_complex_types_from_source_bootstrap` passed (`phalcom-core/tests/core/audit_probes/algebraic_literals.rs`).
  - Verified exact realization: `Complex<Int>(0, 1)` and `Complex<Float>(0.0, 1.0)`.

### 2. Allocation Accounting and N−1 Rejection

- **Root Cause:**
  - `callable_body_product_fingerprint` and exact conformance evidence recomputation used memoized `PortableIdentity` instances, whose `HashMap` allocations bypassed the import budget.
  - An unbudgeted `Arc::new(DocumentationIndex::new())` in Stage 17 leaked 88 bytes.
  - Derived conformance rule fingerprinting allocated memoized alpha-equivalence identity tables in Stage 18 (+3,156 bytes) and Stage 13 (+1,052 bytes).
- **Resolution:**
  - Budgeted `DocumentationIndex` via `allocations.arc(...)` (`phalcom-semantic/src/artifact/import.rs`).
  - Added uncached fingerprinting paths: `PortableIdentity::alpha_equivalent_uncached` (`phalcom-semantic/src/conformance_identity.rs`), `derived_conformance_rule_fingerprint_uncached` (`phalcom-semantic/src/derived_conformance.rs`), and updated `DerivedConformanceRule::from_frozen_parts` to use uncached fingerprinting during artifact import.
- **Evidence (Gate G2):**
  - `full_universe_telosc_load_allocation_equality_and_n_minus_one`:
    - `MODULE MATERIALIZATION`: ledger=1,245,532 observed=1,245,532 delta=0
    - `SEMANTIC WORLD V4 VALIDATION`: ledger=2,850,943 observed=2,850,943 delta=0
    - `SEMANTIC WORLD V4 DECODE + VALIDATION`: ledger=128,153,122 observed=128,153,122 delta=0
    - `TYPE GRAPH IMPORT`: ledger=1,514,971 observed=1,514,971 delta=0
    - `SEMANTIC IMPORT EXACT CHECK`: ledger=327,662,748 observed=327,662,748 delta=0
    - Semantic import N−1 rejection passed: failed closed with `ArtifactError::Allocation` and zero committed debit.
  - Isolated allocation tests passed:
    - `phalcom-semantic`: `query_closure_debits_exact_allocator_requests_and_rolls_back_on_exhaustion`
    - `phalcom-type-meta`: `budgeted_collections_and_allocation_helpers_match_requested_bytes`, `test_allocation_helpers`
    - `phalcom-compiler-artifact`: `container_parse_ledger_matches_allocator_requests`, `legacy_module_world_validation_scratch_is_charged_transactionally`, `query_decode_enforces_measured_transaction_and_section_allocation_bounds`

### 3. Enum Variant Source Order & Warm/Cold Presentation Parity

- **Root Cause:** In cold builds, `TypeStore::union` sorted union members by store-local `TypeId`. In `SEMANTIC_WORLD`, variant roots were previously registered from `enum_table.variants.iter()` (`ParentMap` keyed by `VariantId`), which ordered alphabetically by selector name (`Equal < Greater < Less < Unordered`). As a result, warm builds interned enum cases in alphabetical order rather than AST source order, causing a 12-line divergence in `PresentationSectionV1`.
- **Resolution:**
  - Rooted enum variants and exact case templates under `CanonicalRootFamilyTag::EnumContract` (family 6, which precedes `VariantContract` family 7) in source declaration order (`info.variants`) in both `phalcom-semantic/src/artifact/export.rs` and `roots.rs`.
  - Regenerated `artifacts/universe.telosc` to carry the source-ordered variants.
- **Evidence (Gate G3):**
  - `s4_universe_warm_modes_match_cold` passed across all three dispositions:
    - `Reassembled`: passed (2.54s)
    - `Relowered`: passed (8.30s)
    - `Incremental`: passed (138.39s)
    - All artifact sections, including `PRESENTATION`, matched cold build byte-for-byte.
  - `committed_universe_artifact_is_current` passed: `artifacts/universe.telosc` is byte-for-byte identical to the cold source build.

---

## Verification Summary

| Gate | Target / Test | Command | Outcome |
|---|---|---|---|
| G1 | Generic Contextual Realization | `RUSTFLAGS='' cargo test -p phalcom-core --test core generic_assumed_receiver_realizes_exact_complex_types` | PASS (2 passed) |
| G2 | Semantic Import Allocation Equality & N-1 | `RUSTFLAGS='' cargo test -p phalcom-core --features allocation-diagnostics --test artifact-allocation full_universe_telosc_load_allocation_equality_and_n_minus_one` | PASS (delta = 0, N-1 rejected) |
| G3 | Warm/Cold Parity Across Build Modes | `RUSTFLAGS='' cargo test -p phalcom-core --lib s4_universe_warm_modes_match_cold` | PASS (1 passed) |
| Sync | Fresh Universe Artifact Parity | `RUSTFLAGS='' cargo test -p phalcom-core --test core committed_universe_artifact_is_current` | PASS (1 passed) |
| Crate | Workspace Compilation | `RUSTFLAGS='' cargo check -p phalcom-core -p phalcom-semantic -p phalcom-modules` | PASS (0 errors, 0 warnings) |
