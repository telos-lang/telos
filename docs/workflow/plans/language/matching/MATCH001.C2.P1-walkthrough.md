# MATCH001.C2.P1 Walkthrough — Literals, Discrete Ranges & Complete ORs (Semantic & Static Eval)

## Changes

- **`telos-semantic/src/checker/pattern.rs`**
  - Resolved `Pattern::Bool`, `Pattern::Char`, `Pattern::Int`, `Pattern::String`, `Pattern::Symbol`, and `Pattern::Range` into normalized `ResolvedLiteralPattern` / `ResolvedRangePattern` nodes via `parse_pattern_int` (`BigInt::parse_bytes` with `_` stripping and negation so `-0 == 0 == 0x0 == 0_0`) and `resolve_range_pattern`.
  - Validated discrete `Int` and `Char` range endpoints, emitting `pattern.empty-range` (Error), `pattern.singleton-range` (Warning), and `pattern.range-domain-mismatch` (Error). Uses `CharInterval::from_bounds` so surrogate-gap boundaries (`'\u{D7FF}'..'\\u{E000}'`) and `..'\u{0}'` are exact.
  - Fixed `Pattern::Or` binding-name parity (`B2`): added `collect_syntactic_or_bindings` / `collect_ast_binding_names` to check **syntactic** binding-name parity across **all** alternatives (including zero-binding alternatives like `Some(x) | None` and GADT-refuted alternatives like `ImpossibleCase(a) | ValidCase(b)` and `Expr::Int(x) | Expr::Bool(x)`), while joining resolved bindings from reachable alternatives.
  - Implemented `R5` semantic `pattern.type-union-parens` detection when a bare `Pattern::Name` follows a `TypeTest` in `Pattern::Or`, did not resolve to a contextual nullary variant, and resolves to a type in scope.
- **`telos-semantic/src/checker/expression.rs`**
  - Updated `pattern_common_proof` so `PatternResolution::Or` intersects branch proofs across reachable (`PatternUsefulness::Useful`) alternatives only (falling back to all alternatives if none are useful).
- **`telos-semantic/src/static_eval/pattern.rs`**
  - Extended `match_pattern_against_value_with_membership` for `Bool`, `Char`, `Int` (`StaticInt`), `String`, `Symbol`, `Unit`, `ResolvedRangePattern::Int` (`BigInt`), and `ResolvedRangePattern::Char`.

## Verification

- `cargo test -p telos-semantic --lib static_eval::pattern::tests` — passed.
- `cargo test -p telos-semantic --test semantic adts::matching::bindings` — **22 passed; 0 failed; 1 ignored** (including `match_bind_08_gadt_or_binding_keeps_join_without_common_case_proof`).
- `cargo test -p telos-semantic --test semantic adts::matching::` — **213 passed; 2 failed; 7 ignored** prior to the syntactic OR parity fix (one fixed by syntactic parity above; the remaining `unconditional_exact_case_calls_do_not_request_detached_conditional_methods` is an unrelated Class D failure involving `Secret::Item(_, secret: _)` without any `match` expression).
