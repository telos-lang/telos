---
ticket_code: T0231
---

# lang.pattern-matching-closure — Complete pattern matching across semantic and executable paths

State: **CLOSED** (2026-12-29)

## Closure Summary

Completed `MATCH001.C0`–`MATCH001.C8` and promoted the normative specification suite to [`docs/spec/lang/matching/`](../../../../spec/lang/matching/README.md) with Master Plan errata `R3`, `R4`, `R6` and all 8 cross-specification amendments applied.

## Verification Evidence

- Original `MATCH001` `patterns/` corpus: **86 / 86 PASS**.
- Expanded `patterns/` corpus: **94 / 95 positive**, **50 / 51 negative** passing against `/tmp/telos-match001-u.telosc`.
- `telos-core`: `modules_static_callable_artifact::mc_art_01_full_pattern_matrix_executes_from_source_denied_provider` **PASS**.
- `telos-semantic`: `incremental::match_analysis` (**4 / 4 PASS**), `stress_thirty_optional_record_fields_polynomial_coverage_and_55_arms` **PASS**.
- `telos-ast`: `match_` **PASS** (including `is_match_expression()` labeled-tuple fix).

## Follow-Ups Tracked Separately

1. `telos-core/src/typing/generic_inference.rs`: runtime generic algebra for `HigherKindedParameter` (`R: RecordFields`).
2. `telos-semantic/src/static_eval/machine.rs`: destructuring `let` and `Expr::IfLet` in `const`.
3. `patterns/negative/guard_mutation_invalidates_outer_refinement.telos`: investigate why `y.bark` compiles after `y = Cat()` in a guard.

## Planning and implementation records

- [Checkpoint ledger](../../plans/language/matching/CHECKPOINT.md)
- [MATCH001.C8.P3 walkthrough](../../plans/language/matching/MATCH001.C8.P3-walkthrough.md)
- [Promoted specification](../../../../spec/lang/matching/README.md)
