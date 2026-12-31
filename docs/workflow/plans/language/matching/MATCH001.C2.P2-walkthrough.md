# MATCH001.C2.P2 Walkthrough — `Bool`, `BigInt`, Surrogate-Free `Char`, `String` & `Symbol` Coverage

## Changes

- **`telos-semantic/src/checker/coverage/pattern.rs`**
  - Added `CoveragePattern::{Bool, CharRange, Int, IntRange, String, Symbol}`.
- **`telos-semantic/src/checker/coverage/domain.rs`**
  - Added `DomainDecomposition::{Int, String, Symbol}` and mapped `CoreDeclarationIds::{int, string, symbol}` in `decompose_domain`.
  - Updated `TypeData::Union` handling so open scalar members (`Int`, `String`, `Symbol`) mark `has_open_member = true`.
- **`telos-semantic/src/checker/coverage/inhabitation.rs`**
  - Handled `DomainDecomposition::{Int, String, Symbol}` as open inhabited domains.
- **`telos-semantic/src/checker/coverage/usefulness.rs`**
  - Unified `CoveragePattern::Bool(true/false)` with `Bool::True`/`Bool::False` (R15a) in both `PlainEnumResidual::selection` and `case_matches_pattern`.
  - Replaced scalar-by-scalar `Char` coverage enumeration with `intervals::char_partition` (`CharInterval`, dense ordinals omitting `U+D800..=U+DFFF`).
  - Added `useful_int_candidate` and `useful_int_domain` using `intervals::int_partition` over arbitrary-precision `BigInt` intervals.
  - Added `scalar_pattern_may_match`, `specialize_matrix_for_string_value`, and `specialize_matrix_for_symbol_value` for cross-type non-coercion (`Int <: Number`, `Int </: String`) and open discrete `String`/`Symbol` redundancy (`"a"` vs `"\u{61}"`).
  - Removed dead legacy `Char` enumeration helpers (`UNICODE_SCALAR_COUNT`, `char_values_in_matrix`, `char_pattern_has_wildcard`, `specialize_matrix_for_char_value`, `first_missing_scalar`) and replaced `first_missing_scalar_boundary_tests` with `char_range_surrogate_gap_and_bigint_exhaustiveness`.
- **`telos-semantic/src/checker/pattern.rs`**
  - Mapped `ResolvedLiteralPattern::{Bool, Char, Int, String, Symbol, Unit}` and `ResolvedRangePattern::{Int, Char}` into `CoveragePattern` in `coverage_pattern_for_resolution`.

## Verification

- `cargo test -p telos-semantic --lib checker::coverage` — **11 passed; 0 failed** (including `char_range_surrogate_gap_and_bigint_exhaustiveness`).
