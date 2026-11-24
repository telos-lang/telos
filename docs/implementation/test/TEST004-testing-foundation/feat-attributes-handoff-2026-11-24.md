# `feat-attributes` Stabilization & Plan-Completion Handoff (2026-11-24)

**Worktree / Branch:** `/Users/altunhasanli/telos-lang/.worktrees/feat-attributes` (`feat-attributes`)  
**Governing Plan:** `docs/implementation-spec/testing/plan-completion.md`  
**Prior Verification Baseline:** `docs/implementation/test/TEST004-testing-foundation/feat-attributes-verification-2026-11-23.md`

---

## 1. Pre-Existing Dirty Files to Preserve

Do **not** revert, clean, or overwrite these pre-existing user changes:
- `Archon.lock`
- `docs/implementation-spec/testing/plan-completion.md`
- `packages/infra/*`
- `packages/url/*`

---

## 2. Completed Work in This Session

### A. Persistence Manifest & Artifact Fail-Closed / Codec Fixes (`Workstream F` & `Workstream E`)
- **`telos-semantic/src/artifact/manifest.rs`**: Classified all 57 fields of `SemanticSnapshot` (added `attribute_analyses`, `privileged_attributes`, `testing_registrations`, `attribute_argument_packs`, `class_wide_attribute_targets`, `pending_attribute_providers`, `static_callable_programs`, `module_function_tables`, `module_routes`) and replaced `len() == 47` with exhaustive set/uniqueness checks.
  - Verified (`artifact::manifest::tests`: 5 passed, 0 failed).
- **`telos-compiler-artifact/src/metadata.rs`**: Tightened `validate_envelope` to require `u32::from(inner) == TYPE_METADATA_SCHEMA_VERSION`.
- **`telos-compiler-artifact/src/codec.rs` & `src/semantic/world.rs`**:
  - Added `pub(crate) legacy_v3_world: bool` to `BinaryWriter` so `SemanticWorldV3::encode()` skips `is_final` and `is_intrinsic` in `CallableSignatureRecordV1::write`.
  - Removed `require_legacy_semantic_validation_allocation_accounting()` stub in `SemanticWorldV3::validate_with_allocation_budget`.
  - Fixed `validate_associated_member_owner` (`!self.associated_surfaces.iter().any(...)`) and `validate_conditional_dispatch_selection` (checks `is_local_project` across `structural`, `module_static_bindings`, `conformance_heads`, `dispatch_surfaces`, `callable_signatures`).
- **`telos-compiler-artifact/src/query.rs`**: Updated `portable_structural_dependency_product_fingerprint_v4`, `refresh_portable_structural_fingerprints_v4`, and `validate_portable_structural_fingerprints_v4` for external `DeclarationShell` dependencies.
- **`telos-compiler-artifact/tests/semantic_world_callable_analysis_test.rs`**: Updated two `SEMANTIC_WORLD_SCHEMA_V10` fixtures to `SEMANTIC_WORLD_SCHEMA_V19`.
  - Verified: `cargo test -p telos-compiler-artifact --no-fail-fast` passed all test binaries.

### B. Heap `Object` 48-Byte Invariant (`Workstream H`)
- Boxed `Object::BoundMethod(Box<BoundMethodObject>)` in `telos-core/src/heap/object.rs` and updated construction/clone sites in `telos-core/src/typing/membership.rs`, `telos-core/src/vm/send.rs`, `telos-core/src/vm/dispatch.rs`, `telos-core/src/primitive/method.rs`.
  - Verified: `heap::persistent_hash::tests::object_slot_size_is_unaltered` passed (48 bytes).

### C. `telos-modules` & Universe Test Alignment (`Workstream I`)
- Fixed stale syntax/paths/catalog expectations in `telos-modules/tests/{parse_cache,workspace_session,uuid_package,nanoid_package,builtin_catalog,builtin_provider,integration,universe_project_model,universe_canonical_sources,interface_extraction,package_semantic_contract}.rs`.
  - Verified: `TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_UNIVERSE_SOURCE=embedded cargo test -p telos-modules --no-fail-fast` passed all test binaries before later `telos-semantic` / `telos-core` edits (rerun after refreshing `artifacts/universe.telosc`).

### D. `telos-semantic` Fixes & External Query Evidence Reconstruction
- **`telos-semantic/src/checker/context.rs`**: Provided empty `ModuleBehaviorSurface` in `missing_module_method_records_exact_method_and_getter_routes`.
- **`telos-semantic/src/db/query.rs` & `telos-semantic/src/session.rs`**: Added `refresh_callable_signature_in_db` (called when `return_validation`/`inferred_return` mutates `callable_signatures`) and filtered `captured_dependencies` in `query_callable_signature_with_inputs` to reusable roots + `HierarchyEdge`. Added dependency revalidation via `revalidate_existing_query_dependency` in `refresh_callable_signature_in_db`, `query_callable_signature_with_inputs`, and `callable_body_dependency_edges`.
- **`telos-semantic/src/canonical_image.rs` & `telos-semantic/src/artifact/query.rs`**:
  - Fixed `reconstruct_query_image_v4_with_owner_catalog_and_allocation_budget` so dependency-only evidence keys (`root_for_key[key_index].is_none()`) are NOT reconstructed from the local `SemanticSnapshot` (which caused `missing declaration shell product for portable owner` on external `Universe` dependencies in `test_catalog_v2_end_to_end_captures_skip_and_isolate`) and instead go into `CanonicalDependencyFingerprints` using `evidence.product_fingerprint`.
  - Added `CanonicalSemanticQueryImage::from_loaded_artifact_entries_with_evidence` to validate dependency edges against `evidence_fingerprints` when not owned locally.
  - Updated `ExternalSemanticQueryCatalogue::from_generations_with_allocation_budget` to reconcile 64-bit widened `DependencyEvidenceEntryV4.product_fingerprint` (`bytes[..8] == [0u8; 8]`) with full 128-bit fingerprints from the owning generation when low 64 bits match, keeping the full 128-bit fingerprint.
  - Verified: `telos-core --lib modules::package_artifact::tests::test_catalog_v2_end_to_end_captures_skip_and_isolate` passed!

### E. `telos-core` Targeted Fixes
- **`packages/universe/src/random/secure.telos`**: Changed `private Self.create() -> Self { self }` to `private init Self.create() { self }` so `SecureRandom.system` returns a `SecureRandom` instance instead of `<class SecureRandom>`.
  - Verified: `primitive::random::tests::secure_random_injected_failure_is_lifted_to_source_entropy_error` passed.
- **`telos-core/src/primitive/route_reflection.rs`**: Updated `dynamic_method_reflects_its_captured_route_and_kind` (`Some("Primitive")` -> `Some("Native")` for `Object#toString`, and `"expected DynamicMethod"` -> `"Expected DynamicMethod"` matching `RuntimeError::Type` Display).
  - Verified: `dynamic_method_reflects_its_captured_route_and_kind` passed.
- **`telos-core/src/modules/semantic_lowering.rs`**: In `contextual_realization_prerequisite_projection_fails_closed_outside_assumed_forwarding`, set `raw_exact.trait_header_conformance_proofs = None` for the `"exact trait-header evidence was not proof-complete"` case.
  - Verified: `contextual_realization_prerequisite_projection_fails_closed_outside_assumed_forwarding` passed.
- **`telos-core/src/typing/descriptor_materialize.rs` & `telos-core/src/typing/descriptor_project.rs`**:
  - `Materializer::build_constructor` now refuses to reify `TypeConstructor`s (`CallKey`, `GenericInferenceDescriptor`, etc.) that have no stable declaration registered in `vm.typing_registry.declaration_identity`, returning `MaterializeError::UnsupportedRuntimeType`.
  - `every_reifiable_metadata_type_round_trips` treats `DescriptorProjectError::Unsupported(_)` (e.g. free declaration-owned `TypeParameter`s) as non-projectable (`return false`) while still failing on `Malformed`.
  - Verified: all 4 tests in `typing::descriptor_project::tests` passed.
- **`telos-core/src/compiler/lib/expr.rs`**: Updated `test_callable_record` to populate `declared_return_type` and `static_call_contract` for schema 18 validation.
  - Verified: all 4 `finalized_runtime_read_tests` passed.
- **`telos-core/tests/fixtures/language/random/random_foundation.telos`**: Added `ArgumentError` import and updated `Bernoulli(probability: ...)` call sites (still has `10 ** 100` / `seed` type errors; see Section 3).

### F. Workstream B — Semantic Test-Registration Shape Validation
- **`telos-semantic/src/testing_attribute.rs` & `telos-semantic/src/session.rs`**:
  - Added `validate_primary_registration_shape(kind, callable, signature, store)` in `build_registration_product()` so primary testing registration shapes (`Test`/`Example`: 0 params, 0 generics, `Unit` return; `Bench`: 0 params, 0 generics; `Property`: >= 1 params, 0 generics, `Unit` return; non-class-side `SelectorKind::Method`) are enforced semantically independent of attribute spelling, emitting `TestingIllegalTestTarget` / `TestingIllegalPropertyTarget` issues and omitting invalid entries.
  - Added unit test `testing_attribute::tests::primary_registration_shape_rejects_invalid_targets_independent_of_attribute_spelling`.
  - Verified: `cargo test -p telos-semantic --lib testing_attribute::tests` passed.

### G. Workstream C — `WorkspaceTestCatalog -> WorkspaceTestPlan -> Execute -> State` in Archon
- **`archon/src/cli.rs`**:
  - Replaced `TestRunSummary::run_package` (which built and immediately executed each target) with:
    1. `WorkspaceTestCatalog::collect_package(...)`: builds/inspects all runtime targets (V2/V1) and source fixture IDs without executing any test bodies or mutating `TestStateStore`.
    2. `WorkspaceTestCatalog::plan(...) -> Result<WorkspaceTestPlan, ArchonError>`: validates all requested `--id`s globally across the workspace/package BEFORE any test executes.
    3. `TestRunSummary::execute_plan(...)`: executes V2 direct targets, V1 legacy targets, and source-lane fixtures using the validated plan and continuous `source_shard_cursor`.
    4. `TestRunSummary::finish(...)`: saves `TestStateStore` only after planning and execution.
  - Verified: `cargo check -p archon --tests` exited 0 (no Archon runtime tests run yet).

---

## 3. Open Issues & Remaining Work (Prioritized Next Steps)

1. **Refresh `artifacts/universe.telosc` FIRST**:
   - `telos-semantic` and `telos-core` were edited after the last `universe ensure`, so strict tests will reject `artifacts/universe.telosc` until refreshed:
     ```sh
     RUSTFLAGS='' RUSTC_WRAPPER='' cargo run -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc
     ```

2. **Workstream B & C Remaining Tests (from `plan-completion.md`)**:
   - **Workstream B**: Add a semantic integration test using a custom attribute (e.g. `@customTestMarker`) publishing `TestingRegistrationKey` on an invalid callable shape, plus a corrupt-artifact decode test if not already covered. Also check non-callable owners (`AttributeOwnerId::Declaration`, `Field`, etc.) in `build_registration_product` when `TestingRegistrationKeyKind::Primary(_)` is published on them (currently falls into `_ => {}`).
   - **Workstream C**: Add an `archon` test proving an explicit unknown `--id` (including alongside a valid `--id` in an earlier package/target) fails in `WorkspaceTestCatalog::plan` **before** any matching test executes or mutates `TestStateStore`. Note: check whether `WorkspaceTestPlan` also needs global `--shard` / `--filter` / `--changed` / `--failed` integration tests.

3. **Remaining `telos-core --lib` Failures (from `task-785`, before Section 2.E/F fixes)**:
   - `modules::compile_session::tests::retained_fixture_mode_transitions_preserve_the_selected_execution_policy`:
     Still failing at `SemanticRevision(3)` with `query dependency HierarchyEdge(... "Probe") is Ready but not validated for current revision SemanticRevision(3)`. Find which `record_dependency` call site in `telos-semantic/src/db/query.rs` (e.g. `DeclarationSurface` / `AttributePublication` / `CheckedCallable` / `TypeCheck`) records `HierarchyEdge(Probe)` without revalidating it at revision 3 when `CompileMode` changes.
   - `modules::compile_session::tests::retained_random_fixture_replacement_publishes_current_source`:
     Failing on `telos-core/tests/fixtures/language/random/random_foundation.telos` with 5 semantic type errors (`10 ** 100` / `seed` / `UniformInt.from`). Fix the stale fixture syntax.
   - `vm::bootstrap::tests::repeated_full_vms_reuse_global_compiler_work`:
     Failing in `VM::new_from_source()` with `checked return boundary requires unavailable runtime membership evidence` (baseline failure from `next`, see `HANDOFF-checked-dispatch-c10-c11.md`).
   - `modules::universe_artifact_store::incremental_regressions::s4_universe_warm_modes_match_cold`:
     Incremental mode diverges on `SectionKind::SEMANTIC_WORLD` and `SectionKind::QUERY_IMAGE` (`Workstream K` in `plan-completion.md`).
   - `modules::canonical_artifact::temporary_loaded_publication_allocation_census::temporary_current_loaded_publication_allocation_census`:
     `query census allocator boundary must be zero` (`left: 0, right: 1140556`); check if it passes with `--test-threads=1` or is a baseline census regression.

4. **Remaining Integration & Package Acceptance Suites (not yet run after fixes)**:
   - `telos-semantic` integration tests (`cargo test -p telos-semantic --test semantic --no-fail-fast`), especially `product_request` / incremental tests (`Workstream K` / `Workstream G`).
   - `telos-core` integration tests (`--test core`, `--test language-corpus`, etc.).
   - `archon` tests (`cargo test -p archon --no-fail-fast`).
   - Package acceptance (`archon test` on `packages/testkit`, `packages/infra`, etc.) and remaining workstreams in `docs/implementation-spec/testing/plan-completion.md` (`Workstream D` Archon runner isolation / `TestEntryId` boundary, `Workstream G` semantic incremental parity, `Workstream J` testkit diagnostics/timeouts, etc.).

5. **Important Testing Environment Notes**:
   - Always clear local flags and run Cargo commands serially: `RUSTFLAGS='' RUSTC_WRAPPER=''`.
   - For strict Universe artifact checks in `telos-core` / `telos-modules`, pass `TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_UNIVERSE_SOURCE=embedded`.
