# MATCH001.C8.P2 Walkthrough — `MC-ART-01` Source-Denied `.telosc`, Hostile Wire-Codec, Incremental & Cleanup

- **Program / Plan:** `MATCH001.C8.P2`
- **Completion State:** `IMPLEMENTED`
- **Verification State:** `FOCUSED_TESTED`

## What Changed

1. **`MC-ART-01` source-denied `.telosc` provider/consumer round-trip (`telos-core/tests/core/modules/static_callable_artifact.rs`):**
   - Added `mc_art_01_full_pattern_matrix_executes_from_source_denied_provider` covering ranges (`Int`, `Char`), OR-patterns (both `match` and `let`), nominal product `...` (`Point(x, ...)`), guarded records with `is`, `matches` / `not matches`, recursive `Array` `[h, *t]`, `Map {}` / `Map { "k": v, ... }`, and labeled-tuple `let` + `for` iteration across a source-deleted provider and source-deleted consumer `.telosc`.
   - Caught and fixed **4 real artifact-validation and bytecode bugs**:
     1. `telos-compiler-artifact/src/semantic/world/proof.rs:2464`: `CallablePatternV1::Product` checked `fields.len() != visible_count` instead of `>`, wrongly rejecting `Point(x, ...)` partial nominal patterns.
     2. `telos-compiler-artifact/src/semantic/world/proof.rs:1945`: `validate_declaration_pattern_site` rejected unified irrefutable declaration patterns (`Or`, `Tuple`, `Record`, etc.) introduced in `MATCH001.C3`.
     3. `telos-core/src/artifact/validate.rs:1143` & `validate/tuple_flow.rs:253,334`: `Op::GetTupleSlot` guarded by `Op::MatchTupleShape` in pattern destructuring was wrongly required to have an expression-level `TupleProjection` site.
     4. `telos-core/src/compiler/lib/patterns.rs:1233`: `emit_required_labeled_tuple_value` reserved `$destructure_tuple_label_value` inside only the found branch, causing a bytecode verifier stack-height mismatch at merge; hoisted `reserve_pack_scratch` before the branch.
     5. `telos-core/src/compiler/lib/patterns.rs:1032`: `compile_certified_product_binding` emitted `emit_pattern_mismatch_raise` (requiring an `Error` runtime link in modules that don't import `Error`) on the unreachable fallthrough of a certified irrefutable declaration; replaced with `Bytecode::MatchInvariantFailure`.
2. **Hostile wire-codec verification (`telos-compiler-artifact/src/semantic/world.rs`):**
   - Added `selector_base_pattern_rejects_reserved_tag_2_and_roundtrips_0_1_3` proving `SelectorBasePatternV1::read` rejects reserved tag `2` (`R2`) and round-trips tags `0`, `1`, and `3`.
3. **Incremental invalidation (`telos-semantic/tests/semantic/incremental/match_analysis.rs`):**
   - Added `incr_match_invalidation_on_guard_range_rest_selector_and_matches_edits` verifying incremental updates across guard edits (`MatchGuardAlwaysFalse`), range bound edits (`PatternEmptyRange`), `matches` edits (`MatchesAlwaysTrue`), nominal `...`, selector patterns, and clean revert agreement with cold analysis.
4. **Follow-up verification & warning cleanup:**
   - Added `let_destructuring_labeled_tuple_and_rest_binds_all_lanes` in `telos-semantic/tests/semantic/adts/matching/patterns.rs`.
   - Cleaned up all 9 unused-import and dead-code warnings across `telos-semantic` (`metadata/export.rs`, `types/projection.rs`, `types/row.rs`, `checker/coverage/pattern.rs`, `checker/pattern.rs`, `tests/semantic/foundations/type_members.rs`) and `telos-core` (`artifact/project.rs`, `primitive/selector_pattern.rs`, `vm/send.rs`).

## Verification Performed

- `cargo test -p telos-compiler-artifact selector_base_pattern_rejects_reserved_tag_2_and_roundtrips_0_1_3` — **PASS**
- `cargo test -p telos-semantic --test semantic incremental::match_analysis` — **4/4 PASS**
- `cargo test -p telos-semantic --test semantic adts::matching::patterns::let_destructuring_labeled_tuple_and_rest_binds_all_lanes` — **PASS**
- `cargo test -p telos-core --test core mc_art_01_full_pattern_matrix_executes_from_source_denied_provider` — **PASS**
