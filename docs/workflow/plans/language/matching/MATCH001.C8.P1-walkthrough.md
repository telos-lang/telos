# MATCH001.C8.P1 Walkthrough — Witness Formatter & LSP Tooling

## Summary
- Added `telos-semantic/src/tooling/witness_format.rs` covering all 17 `CoverageWitness` variants with `#` prefix handling for `Selector`/`SelectorPattern` and viewer-scoped nominal filtering (`DATA-WITNESS-PROJECTED`, `DATA-DIAG-NO-LEAK`).
- Wired `format_coverage_witnesses` into `DiagnosticCode::MatchNonExhaustive` in `telos-semantic/src/checker/expression.rs`.
- Removed the unreachable `CoverageWitness::Char(_)` arm in `telos-semantic/src/tooling/patterns.rs`.
- Fixed the active privacy leak in `telos-lsp/src/completion.rs` (`Owner::` completion now filters private variants and hidden payload snippets).
- Upgraded `fill_missing_match_arms_action` in `telos-lsp/src/code_actions.rs` to insert formatted missing-case witness arms.

## Verification
- `telos-semantic --lib tooling::`: **1 passed; 0 failed**
- `telos-lsp --test ide_experience_regression`: **43 passed; 2 failed** (Class D: `_tag` / `user_getter_setter`; all match/completion/code-action tests passed)
