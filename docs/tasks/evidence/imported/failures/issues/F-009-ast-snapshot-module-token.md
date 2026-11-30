# F-009: two AST parser snapshots lack the `"module"` expected token

**Status:** open. Likely pre-existing, but no baseline run has confirmed it.
**Index:** [README](../README.md). **Run:** [2026-10-31 partial run](../2026-10-31-telos-partial-run-s01-member-const.md).

## Symptom

```text
parser::error_display_trailing_garbage
parser::error_missing_expression
```

Both fail on the expected-token list. The snapshot has no `"module"` entry. The actual error includes `"module"`:

```text
-Expected one of "true", "false", "nil", "self", ...
+Expected one of "true", "false", "nil", "module", "self", ...
```

## Analysis

- `telos-ast/tests/snapshots/integration__parser__error_missing_expression.snap` at `HEAD` has no `"module"` entry.
- `HEAD`'s parser contains the module-expression handling (`module_expression_starts_here`). It was introduced in commit `d8c9015f5` (`feat(ast): add module-function and data syntax parsing`). The snapshot was not regenerated when that change landed.
- The S01 change does not touch expression parsing.

## Reproduction

```bash
cargo test -p telos-ast --test integration -- parser::error_missing_expression parser::error_display_trailing_garbage
```

## Ruled out

- The S01 change. It does not touch expression parsing, and these tests fail on the expected-token list, not on member syntax.

## Next steps

1. Run the same command at `d8c9015f5` or `d70b637c8` to confirm the failure is pre-existing.
2. If confirmed, update both snapshots in a separate commit that names `d8c9015f5` as the cause. The S01 change did not update them, so as to keep its diff scoped.
