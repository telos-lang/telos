# MATCH001.C3.P3 Walkthrough — Unified Sites, Pure VM Lowering & Legacy Helper Deletion

## Changes Made
- `telos-semantic/src/checker/pattern.rs` & `telos-semantic/src/checker/statement.rs`: expanded unified declaration-site coverage checking (`resolve_declaration_product`) to admit proven-total OR patterns (`let (Result::Ok(x) | Result::Error(x)) = r`) and lifted the `const` product ban.
- `telos-core/src/modules/semantic_lowering.rs`:
  - Expanded `ExecutablePattern::Tuple` with `pos_rest`/`lab_rest`/`complete_rest`, `List` with `owner_mask`, `Record` with `FieldKey` + `rest`, and `Map` with `MapPatternMode`.
  - Fixed `ResolvedMapKey::Bool(b)` lowering to emit `MapPatternKey::Bool(*b)` instead of `Symbol`.
  - Replaced `LoweringPatternRecordKey::label_str` with `to_field_key`.
- `telos-core/src/modules/materialize.rs`: updated `remap_executable_pattern_recipes` for the expanded `ExecutablePattern` fields.
- `telos-core/src/compiler/lib/patterns.rs`:
  - Lowered `Tuple`, `List`/`Array`/`Vector`, `Record`, and `Map` exclusively through pure VM opcodes (`MatchTupleShape`, `CheckTupleLabelAt`, `GetTupleSlot`, `SliceTupleRest`, `MatchSequenceShape`, `GetSequenceElement`, `SliceSequenceRest`, `MatchRecordShape`, `TryGetRecordField`, `SliceRecordRest`, `MatchMapShape`, `TryGetMapStaticKey`).
  - Added `field_key_value` supporting `Symbol`, `String`, `Int` (`StaticInt`/`BigInt`), and `Bool`.
  - Deleted 8 dead legacy user-dispatch helpers (`emit_class_test`, `emit_size_test`, `emit_option_test`, `emit_element_temp_at_depth`, `emit_labeled_tuple_value_temp_at_depth`, `emit_option_value_temp_at_depth`, `emit_lookup_temp_at_depth`, `emit_list_rest_temp_at_depth`; `-142` lines).
- `telos-core/src/vm/pattern_ops.rs`: updated `exec_slice_sequence_rest` to allocate `List` for `List`, fresh mutable `Array` for `Array` (R7), and `Vector` with re-derived `Vector<T, N - start>` runtime type for `Vector` (R6).
- `telos-core/src/compiler/lib/loops.rs`: routed single-lane `for` dispatch through `self.pattern_site_spec(LoweringSiteKind::ForLanePattern, ...)` instead of inspecting raw AST `Pattern::Name`.
- **Fixtures (`telos-core/tests/fixtures/language/patterns/`):** added 15 new drivers (`products/`, `collections/`, `sites/`, and 7 new `negative/` cases) and updated `patterns/README.md` (`"patterns": 53` total drivers).

## Verification
- `cargo test -p telos-core --lib compiler::lib::patterns` — **3 passed; 0 failed**.
- `cargo test -p telos-core --test language-corpus corpus::corpus_inventory -- --exact --nocapture` — **passed** (`"patterns": 53` drivers, 884 total).
- `TELOS_UNIVERSE_ARTIFACT='' TELOS_CORPUS_CASE=patterns/negative cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture` — **22 passed; 0 failed**.
