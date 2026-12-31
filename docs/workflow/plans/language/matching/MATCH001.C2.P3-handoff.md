# MATCH001.C2.P3 Handoff (`MATCH001.C2` Complete)

## Established Interfaces & Suite Layout

- `ExecutablePattern` in `telos-core/src/modules/semantic_lowering.rs` now projects `Bool`, `Char`, `Int` (`StaticInt`), `String`, `Symbol`, `IntRange`, and `CharRange` (`Unit` maps to empty `Tuple`).
- Pattern compilation in `telos-core/src/compiler/lib/patterns.rs` lowers literals/ranges exclusively through `Bytecode::Same`, `Bytecode::MatchIntRange`, and `Bytecode::MatchCharRange`.
- `packages/universe/src/string.telos` and `packages/universe/src/text/substring.telos` no longer trigger R14 `Blocked` coverage in `canonical_universe.rs`.
- Organized TelosDoc matching fixture suite lives under `telos-core/tests/fixtures/language/patterns/` (`README.md`, `literals/`, `ranges/`, `or_patterns/`, `warnings/`, `negative/` — 38 registered drivers).

## Deferred / Baseline Blockers

- **Class D (dirty-tree Universe WIP):** Running positive/warning `language-corpus` fixtures (including untouched `tuples/access/lookup.telos`) currently fails with `[associated.generic.underconstrained] associated generic value ExactCase<Option::None, Option<T>>`. Once the unrelated Universe WIP is resolved, re-run `TELOS_UNIVERSE_ARTIFACT='' cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture` to execute all 23 positive/warning fixtures end-to-end on the VM.
- **Class D (pre-existing semantic test):** `semantic::adts::matching::patterns::unconditional_exact_case_calls_do_not_request_detached_conditional_methods` fails with empty `calls` (`Secret::Item(_, secret: _)`, no `match` expression).

## Next Action

Begin **`MATCH001.C3`** (Products, Sums, Anonymous `Tuple`/`Record`, Collections & Unified Sites), and expand `telos-core/tests/fixtures/language/patterns/{products,collections,sites}/` alongside it.
