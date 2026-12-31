# MATCH001.C5.P1 Walkthrough — `#name` Disambiguation, Open 5-Way `Selector` Coverage & Static/Runtime Execution

- **Completion State:** `IMPLEMENTED`
- **Verification State:** `FOCUSED_TESTED`

## Changes Made
- **Core identities (`telos-semantic/src/core_surface/identity.rs`):** Added `CoreDeclarationIds::selector` (`UniverseKey::Selector`) and `DispatchUniverseIds::invocation` (`universe.callable.dispatch::Invocation`).
- **Open 5-way `Selector` coverage (`telos-semantic/src/checker/coverage/{pattern.rs, domain.rs, selector_domain.rs, usefulness.rs, inhabitation.rs, mod.rs}`):**
  - Added `CoveragePattern::Selector` and `CoveragePattern::SelectorPattern`.
  - Added `DomainDecomposition::OpenSelector` before `data_table` inspection (`R15b`: `SelectorDomain` takes precedence over `intrinsic data Selector`).
  - Implemented `selector_domain.rs` with `ALL_SELECTOR_KINDS`, `universal_pattern_for_kind`, `slice_selector_pattern_for_kind`, `is_universal_for_kind`, `selector_pattern_subsumes`, `expand_selector_head` (handling `Or` rows in `matrix`), and `useful_open_selector_domain` (`MC-SEL-04`, preserving `Unrepresentable -> Blocked(ReflectionBoundary)`).
  - Fixed `slice_selector_pattern_for_kind` to construct `SelectorPattern` directly instead of via `SelectorPattern::new`, preventing exact method/subscript selectors (`has_gap == false`) from being dropped as `Err(MissingGap)`.
- **`#name` disambiguation (`telos-semantic/src/checker/pattern.rs`):**
  - Replaced the `Pattern::Selector { .. } => PatternResolution::Wildcard` stub with `resolve_selector_pattern`.
  - Disambiguates bare `#name` using `prove_disjoint` against `Selector` and `Symbol` (emitting `DiagnosticCode::PatternAmbiguousSymbolOrSelector` when both overlap, `MC-SEL-05`), and normalizes unambiguous exact/pattern spellings (`MC-SEL-06`).
  - Updated `coverage_pattern_for_resolution` to emit `CoveragePattern::Selector` / `CoveragePattern::SelectorPattern`.
- **Static evaluation (`telos-semantic/src/static_value/store.rs`, `telos-semantic/src/static_eval/pattern.rs`):**
  - Added `StaticValueStore::decode_selector_value` to decode `StaticValueData::Data` owned by `UniverseKey::Selector` without exposing `StaticPackId`.
  - Wired `PatternResolution::Selector` and `PatternResolution::SelectorPattern` in `static_eval/pattern.rs`.
- **VM lowering (`telos-core/src/modules/{semantic_lowering.rs, materialize.rs}`, `telos-core/src/compiler/lib/{patterns.rs, match_expr.rs}`):**
  - Added `ExecutablePattern::SelectorPattern(telos_common::selector::SelectorPattern)` reusing the existing `MatchSelectorPattern` opcode (`tag 173`, `V50`/`ABI22` — zero schema/opcode bumps).
  - Lowered `PatternResolution::{Selector, SelectorPattern}` via `SelectorPatternObject::compile` + `Bytecode::MatchSelectorPattern` + `JumpIfFalse`, and added match arms in `count_pattern_temp_depth`, `remap_executable_pattern_recipes`, and `emit_virtual_variant_pattern`.
- **Fixtures (7 new drivers, 70 total `patterns` drivers / 901 total corpus drivers):**
  - Added `patterns/selectors/{open_five_way_partition, symbol_vs_selector, operators_and_subscripts, closed_interception_store, multi_arm_format}.telos`, `patterns/negative/ambiguous_symbol_or_selector.telos`, and `patterns/warnings/interception_reserved_root.telos`.
  - Updated `telos-core/tests/fixtures/language/patterns/README.md`.

## Verification Evidence
- `RUSTFLAGS='' cargo test -p telos-semantic --lib checker::coverage::selector_domain::tests` — **2 passed; 0 failed** (after `surface_from_row` and `slice_selector_pattern_for_kind` fixes)
- `RUSTFLAGS='' cargo test -p telos-semantic --lib checker::coverage` — **11 passed; 0 failed** (before adding the 2 new `selector_domain` tests; 13 total with them)
- `RUSTFLAGS='' cargo test -p telos-semantic --lib static_eval::pattern::tests` — **3 passed; 0 failed**
- `RUSTFLAGS='' cargo test -p telos-core --lib compiler::lib::patterns` — **3 passed; 0 failed**
- `TELOS_UNIVERSE_ARTIFACT='' cargo test -p telos-core --test language-corpus corpus::corpus_inventory -- --exact --nocapture` — **passed** (`"patterns": 70`, `901` total)
- `TELOS_UNIVERSE_ARTIFACT='' TELOS_CORPUS_CASE=patterns/negative cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture` — **28 passed; 0 failed** (including `ambiguous_symbol_or_selector.telos`)
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::` — **216 passed; 0 failed; 7 ignored**
- `RUSTFLAGS='' cargo test -p telos-core --test core core_symbol_selector` — **7 passed; 0 failed**

## Deferred / Baseline Notes
- Positive/warning `language-corpus` execution for `patterns/selectors/` and `patterns/warnings/interception_reserved_root.telos` remains blocked by pre-existing dirty-tree Universe WIP (`[associated.generic.underconstrained]` / `[lint.deprecated]`).
