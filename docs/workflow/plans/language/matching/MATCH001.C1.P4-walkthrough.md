# MATCH001.C1.P4 Walkthrough — `V79`/`V7` Persistence & Lowering IR Lock

- **Plan:** `MATCH001.C1.P4`
- **Completion State:** `IMPLEMENTED`
- **Verification State:** `FOCUSED_TESTED`

## Summary of Changes

1. **`telos-compiler-artifact` (`SEMANTIC_WORLD_SCHEMA_V79` / `QUERY_FINGERPRINT_ABI_V7`):**
   - `src/header.rs`: Added `QUERY_FINGERPRINT_ABI_V7 = 7` and bumped `QUERY_FINGERPRINT_ABI_CURRENT`.
   - `src/codec.rs`: Added `legacy_pre_v79_world` flag on `BinaryWriter`.
   - `src/semantic/world.rs`: Added `SEMANTIC_WORLD_SCHEMA_V79 = 79`, bumped `SEMANTIC_WORLD_SCHEMA_CURRENT`, added `SelectorBasePatternV1` (`0 => Named`, `1 => Subscript`, `3 => Any`, reserving tag `2` forever per R2) and `SelectorPatternSpecV2`, extended `SelectorKindPatternV1` with `4 => Any` gated on `>= V79`, and added trailing `match_test_resolutions: CallableMatchTestTableV1` (R10) to `CallableAnalysisRecordV1`/`V2`.
   - `src/semantic/world/proof.rs`: Added `WireBigIntV1`, `CallableGuardDispositionV1`, `CallableMatchGuardV1`, `CallableMatchGuardFieldV1`, `CallableDynamicBoundaryFlagV1`, `CallableRestPlanV1`, `CallableMapPatternKeyV2`, `CallableMapEntryV2`, `CallableMapPatternModeV1`, `CallableOrAlternativeV1`, `CallableTuplePositionalEntryV2`, `CallableTupleLabeledEntryV2`, `CallableRecordFieldV2`, `CallableMatchTestClassificationV1`, `CallableMatchTestResolutionV1`, and `CallableMatchTestTableV1`. Extended `CallablePatternV1` with V79-gated tags `12..=26`, extended `CallableMatchArmV1` with `guard` and `CallablePatternSiteResolutionV1` with `checked_dynamic_boundary`, keeping `V8..=V78` backward-decodable. Updated `collect_case_candidates`, `mark_wire_pattern_bindings`, and `ProofValidator::pattern`.
   - Updated test record initializers in `tests/semantic_world_callable_analysis_test.rs`, `tests/round_trip_test.rs`, and `tests/tuple_hostile_matrix.rs`.

2. **`telos-semantic` (Export / Import / Bridge Removal):**
   - `src/artifact/export/proof.rs` & `src/artifact/export.rs`: Wired V79 export for literals/ranges/selectors/`SelectorPatternSpecV2`/`OrV2`/arm guards/`checked_dynamic_boundary` and `match_test_resolutions`.
   - `src/artifact/import/proof.rs` & `src/artifact/import.rs`: Wired V79 import for `CallablePatternV1` tags `12..=26`, arm guards, `checked_dynamic_boundary`, and `match_test_resolutions`; replaced the temporary C1.P1 bridge (`Arc::new(Default::default())`) at `import.rs` with `proofs.match_tests`.
   - `src/artifact/denotation_import.rs`, `export.rs`, `import.rs`: Handled `SelectorKindPatternV1::Any`. (Note: `src/types/artifact.rs` uses `telos_type_meta::SelectorKindPatternV1`, which remains unchanged.)
   - Updated test initializers in `src/artifact/import.rs` and `src/artifact/compatibility_tests.rs`.

3. **`telos-core` (Lowering Projection Fix):**
   - `src/modules/semantic_lowering.rs`: Fixed nominal `...` product pattern projection (`!product.has_rest && product.fields.len() != projectable_count`) with duplicate component rejection.
   - `artifacts/universe.telosc` was **not** regenerated (reserved for `MATCH001.C8.P3` per R16).

## Verification Performed (All Required `MATCH001.C1` Closeout Gates)

- `cargo test -p telos-compiler-artifact --lib executable::instruction::tests` — **4 passed; 0 failed**
- `cargo test -p telos-compiler-artifact --test executable_image_codec_test` — **59 passed; 0 failed**
- `cargo test -p telos-compiler-artifact --test semantic_world_callable_analysis_test` — **32 passed; 0 failed**
- `cargo test -p telos-semantic --lib checker::coverage` — **11 passed; 0 failed**
- `cargo test -p telos-semantic --lib types::proof` — **3 passed; 0 failed**
- `cargo test -p telos-semantic --test semantic adts::matching::exhaustiveness` — **38 passed; 0 failed; 3 ignored**
- `cargo test -p telos-semantic --test semantic incremental::match_analysis` — **3 passed; 0 failed**
- `cargo check --workspace --all-targets` — **exit 0** (0 errors)
- Selective `rustfmt --edition 2024 --config skip_children=true` applied to all touched C1.P4 files.

## Deliberately Deferred to Feature Checkpoints (C2–C7)

- Expanding `ExecutablePattern` / `MatchTestLoweringSpec` / `collect_product_pattern_type_roots` in `telos-core/src/modules/semantic_lowering.rs` and the corresponding `telos-core/src/compiler/lib/patterns.rs` lowering arms is done incrementally as each feature lands in `C2` (Literals, Ranges & ORs), `C3` (Products, Tuple, Record, Sequence, Map & Sites), `C4` (`P is T` / `TestOf<B>`), `C5` (Selectors), `C6` (`matches`), and `C7` (Guards), so compiler consumers remain green at every checkpoint.
