# G4c / G5c — Decoder compatibility, V17 wire reconciliation, and stack-safe semantic qualification

- **Date:** 2026-12-14
- **Branch / Base:** `feat/const-data` · `HEAD 9d52792c5`
- **Disposition:** `G4c` / `G5c` `IMPLEMENTED` + `FOCUSED_TESTED` · workspace `BASELINE_BLOCKED` (pre-existing semantic/core/lint drift)

## Summary of changes

1. **Decoder-specific V43 downgrade & illegal Symbol/Range descriptor coverage**
   - Added `stable_tuple_v43_downgrade_and_illegal_symbol_or_range_descriptors_fail_decode` in `telos-compiler-artifact/tests/executable_image_codec_test.rs`.
   - Exercises `ExecutableImageV1::decode` directly on wire-mutated bytes:
     - V44 `RangeSlice` round-trip (`PASS`).
     - V44 `RangeSlice` with `upper_inclusive: true` and `upper: None` -> rejected at `validate_shape` (`"invalid checked Tuple at site profile"`), transactional `AllocationBudget` preserved.
     - V44 `RangeSlice` with invalid `key_range` presence tag `2` -> rejected (`"invalid checked Tuple Range key presence"`).
     - V43-framed bytes carrying `RangeSlice` operation tag `4` -> rejected at `validate_shape` (`"invalid checked Tuple at site profile: schema=43"`), transactional `AllocationBudget` preserved.
     - `SafeSymbolLookup` (tag `1`) and `RaisingSymbolLookup` (tag `3`) with `key_symbol: None` -> rejected (`"invalid checked Tuple at site profile"`); invalid presence tag `2` -> rejected (`"invalid checked Tuple Symbol key presence"`).
     - `SafeIntegerLookup` (tag `0`) and `RaisingIntegerLookup` (tag `2`) with `key_symbol: Some("ready")` -> rejected (`"invalid checked Tuple at site profile"`).

2. **Historical V17 & pre-V58 `SemanticWorldV4` wire compatibility**
   - **Root cause found:** `StaticTupleLaneRowsV1::read` (`telos-compiler-artifact/src/semantic/static_value.rs`) only checked `!input.reader.has_remaining()`. Inside `SemanticWorldV4` (`type_graph.values` and `static_values`), `has_remaining()` is always `true`, causing any `SemanticWorldV4` with `schema < SEMANTIC_WORLD_SCHEMA_V58` to misread subsequent enclosing fields as `tuple_lanes`.
   - **Production fixes:**
     - `StaticTupleLaneRowsV1::read` now returns `Ok(Self::default())` when `input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V58)`.
     - Added `BinaryWriter::legacy_pre_v58_world` (`telos-compiler-artifact/src/codec.rs`) and set it in `SemanticWorldV3::encode()` (`telos-compiler-artifact/src/semantic/world.rs`).
     - Added `#[doc(hidden)]` legacy fixture writers (`encode_legacy_v17_fixture`, `encode_for_legacy_schema_fixture`) and updated `telos-compiler-artifact/tests/round_trip_test.rs` (`V17`, `V40`, `V41`, `V55`) to emit authentic pre-V58 / pre-V18 wire layouts.
   - **Result:** Complete `RUSTFLAGS='' cargo test -p telos-compiler-artifact` suite passed (`74` lib, `56` `executable_image_codec_test`, `25/25` `round_trip_test`, `32` `semantic_world_callable_analysis_test`, `7` `semantic_world_enum_requirements_test`, `7` `stable_identity_test`, `3` `static_value_test`, `4` `static_value_transport_test`).

3. **Bounded-stack semantic regression (`ordinary_float_horner_expression_is_stack_safe_without_realization`)**
   - **Root cause found:** In debug builds (`opt-level = 0`), two recursive AST traversals overflowed the 2 MiB test worker stack on the 64-deep Horner expression (126 nested binary nodes):
     1. `telos-semantic/src/checker/expression.rs`: cold `missing_inference_owner` diagnostics and post-operand `TypedExpression` temporaries in `synthesize_binding_binary_expr` and `synthesize_ordinary_binary_expr` inflated every recursive binary frame. Extracted into `#[cold] #[inline(never)] missing_inference_owner_expr`, `#[inline(never)] finish_expression_analysis`, `#[inline(never)] finish_binding_binary_expr`, and `#[inline(never)] finish_ordinary_binary_expr`.
     2. `telos-semantic/src/source_index/occurrence.rs`: `OccurrenceBuilder::expr` held an ~8 KiB `match` frame across every recursive binary step, overflowing in `BTreeMap::insert_recursing::<SourceSiteId, SourceSite>`. Made `OccurrenceBuilder::expr` tail-iterative over right-leaning `Expr::Binary` chains and isolated the `match` in `#[inline(never)] expr_non_binary`.
   - **Result:** `ordinary_float_horner_expression_is_stack_safe_without_realization` passed in `3.47s` on the untouched 2 MiB worker stack.

4. **Pre-T10 `type_member_closure.rs` test reconciliation & broad suite classification**
   - Updated `stable_tuple_g3_exact_nominal_inhabitance_and_dependencies` (`telos-semantic/tests/semantic/integration/type_member_closure.rs:1435`) to assert T10's `Guaranteed` resolution for fixed `(T,).at(0)` while asserting `Observation::Symbolic` for open-tail `(*: T).at(0)`.
   - **Focused Stable Tuples verification (all PASS):**
     - `telos-semantic --test semantic` filters `stable_tuple`, `tuple_slice`, `tuple_projection`, and `--lib stable_tuple_calculus` (`5/5`): all passed.
     - `telos-core --test core` strict (`TELOS_DENY_SOURCE_BOOTSTRAP=1 TELOS_UNIVERSE_ARTIFACT_STRICT=1`): `stable_tuple_g4` (`23/23`), `stable_tuple_g5` (`2/2`).
     - `telos-core --lib`: `stable_tuple_g4c` and `iteration_and_assumed_family_requirement_recipes_use_installed_module_pool` (`1/1`) passed.
   - **Broad suite attribution:**
     - `telos-semantic --test semantic` (source-enabled, `RUST_MIN_STACK=33554432`): `2,811 passed; 123 failed; 23 ignored` before the `type_member_closure.rs:1435` fix (and `stable_tuple_g3_exact_nominal_inhabitance_and_dependencies` passed individually after the fix). The remaining 122 failures are pre-existing baseline failures `D` (symbolic static constant identity, ADT/data body grammar, behavioral family activation, `numeric.complex` / `numeric.float_complex` inference/name resolution, `PositionalPack`, `universe:random::Generator`, etc.).
     - `telos-core --test core` with `TELOS_UNIVERSE_ARTIFACT_STRICT=1` and `TELOS_DENY_SOURCE_BOOTSTRAP` unset: `260 passed; 1,227 failed; 25 ignored` (`1,086` panics from `TELOS_UNIVERSE_ARTIFACT_STRICT` forbidding regeneration of `artifacts/universe.telosc` whose compiler producer fingerprint predates V68/V44).
   - **Formatting & diff integrity:**
     - `rustfmt --check` passed on all 9 modified files; `git diff --check` passed.
     - Pre-existing workspace `fmt` drift (`static_constants.rs`) and `clippy` baseline blockers (`telos-native-surface/src/lib.rs:564`, `telos-ast/src/ast.rs:28`, `telos-ast/src/lexer.rs:372`) remain untouched.
