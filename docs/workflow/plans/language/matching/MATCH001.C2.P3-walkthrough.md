# MATCH001.C2.P3 Walkthrough — Pure VM Lowering, Universe R14 Fix & Organized `patterns/` Fixture Suite

## Changes

- **`telos-core/src/modules/semantic_lowering.rs`**
  - Expanded `ExecutablePattern` with `Bool`, `Int`, `String`, `Symbol`, `IntRange`, and `CharRange` (mapping `Unit` to empty `Tuple`), and wired their projections in `project_pattern_resolution`.
- **`telos-core/src/compiler/lib/patterns.rs`**
  - Updated `count_pattern_temp_depth` (0 scratch slots for literals/ranges) and `emit_executable_pattern_at_depth` to emit pure `Bytecode::Same` (zero user sends; `LargeInt` for out-of-`i64` constants), `Bytecode::MatchIntRange`, and `Bytecode::MatchCharRange(PackedCharRange::new(..))`.
- **`telos-core/src/compiler/lib/match_expr.rs` & `telos-core/src/modules/materialize.rs`**
  - Handled the 6 new literal/range `ExecutablePattern` variants in `emit_virtual_variant_pattern` (jump to fail) and `remap_executable_pattern_recipes` (no-op).
- **Universe R14 compatibility fixes** (behavior-preserving):
  - `packages/universe/src/string.telos` (`String#contains`) and `packages/universe/src/text/substring.telos` (`Substring#contains`): replaced `match opt { Option::Some(_) => true, _ => false }` on dynamic `pattern.findIn(...)` results with `return pattern.findIn(..., 0).isSome`, unblocking `canonical_universe.rs` under R14 (strict sticky `Blocked` coverage).
- **Organized core language matching fixture suite (`telos-core/tests/fixtures/language/patterns/`)**:
  - Added `README.md` mirroring `tuples/README.md`.
  - `literals/`: `booleans.telos`, `integers.telos`, `int_vs_float_identity.telos`, `chars.telos`, `strings.telos`, `symbols.telos`, `zero_dispatch_equality.telos`.
  - `ranges/`: `int_ranges.telos`, `int_bigint_exhaustive.telos`, `char_ranges.telos`, `char_surrogate_gap_exhaustive.telos`.
  - `or_patterns/`: `basic_or.telos`, `nested_or.telos`, `binding_type_union.telos`, `or_proof_intersection.telos`.
  - `warnings/`: `singleton_range_warning.telos`, `unreachable_bool_variant_alias.telos`, `unreachable_normalized_string.telos`, `unreachable_normalized_zero.telos`.
  - `negative/`: updated `or_patterns_require_same_bindings.telos` to `"pattern.or-binding-mismatch"` and added 14 new fixtures covering `pattern.float-literal-unsupported`, `pattern.interpolated-string`, `pattern.empty-range`, `pattern.range-domain-mismatch`, `pattern.or-binding-mismatch`, `pattern.duplicate-binding`, `pattern.type-union-parens`, and `match.non-exhaustive`.

## Verification

- `cargo test -p telos-core --test language-corpus corpus::corpus_inventory -- --exact --nocapture` — **passed** (`"patterns": 38` drivers, 40 groups, 869 total drivers).
- `TELOS_UNIVERSE_ARTIFACT='' TELOS_CORPUS_CASE=patterns/negative cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture` — **15 passed; 0 failed**.
- `TELOS_UNIVERSE_ARTIFACT='' cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture` — **BASELINE_BLOCKED (Class D)** by a pre-existing dirty-tree Universe error (`[associated.generic.underconstrained] associated generic value ExactCase<Option::None, Option<T>> is underconstrained`); confirmed identical failure on untouched `tuples/access/lookup.telos`. All 4 `patterns/warnings/*.telos` fixtures emitted their exact expected warnings (`pattern.singleton-range` / `match.unreachable-arm`), and zero pattern errors appeared in any of the 22 other positive fixtures.
