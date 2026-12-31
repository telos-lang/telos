# MATCH001.C0.P2 Walkthrough — `telos-ast` Lexer, Errors, AST & Parser

- **Crate:** `telos-ast`
- **Completed:**
  - Unicode escapes (`\u{HEX}`, `\0`) in strings and quoted symbols via shared `scan_unicode_escape`.
  - Added 8 `SyntaxErrorKind` spec codes in `error.rs`.
  - Added full `Pattern` variant set, two-lane `Tuple`, `*PatternRest` enums, `MatchArm.guard`, `Expr::MatchTest`, `SelectorPatternBaseSyntax`, removed `RelationOp::Matches`, and updated `StructuralHash`.
  - Added `CallableTypeNoUnion`, `P is T` / `is T` / `(P is T) is U`, literal/range/`Map`/`Record`/`List`/two-lane `Tuple` patterns, guards, `matches`/`not matches`, control-header `{` disambiguation, and selector patterns (`#...`, `#_*`, `#name=`).
  - Removed unused `parse_paren_type` and `parse_postfix_type` from `telos-ast/src/parser.rs`.
  - Fixed C0-affected tests/snapshots: `parser::recovers_across_multiple_broken_statements`, `parser::error_unexpected_token`, `parser::error_display_is_not_a_panic`.
- **Verification:** `cargo check -p telos-ast` passed cleanly (exit 0, 0 warnings). 11 pre-existing/unrelated `telos-ast` integration failures are logged in `CHECKPOINT.md`.
