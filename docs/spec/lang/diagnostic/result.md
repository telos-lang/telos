# Result

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the current `Result<T,E>` data family and its success/error
case names.

## Shape

```telos
data Result<T, E> {
  Ok(_ value: T)
  Error(_ error: E)
}
```

The failure type parameter `E` is unconstrained. A Result failure therefore
need not be an instance of class `Error`.

The canonical current failure variant name is `Result::Error`, not
`Result::Err`.

## Operations

Current Result behavior includes:

- elimination through `match`;
- `map`, `mapErr`, and `mapBoth`;
- sequencing with `andThen` and `orElse`;
- observation with `inspect` and `inspectErr`;
- extraction/defaulting through `unwrap`, `unwrapErr`, `expect`,
  `expectErr`, `unwrapOr`, and `unwrapOrElse`;
- `flatten`, `transpose`, `ok`, and `err`.

These operations preserve the two-case `Ok` / `Error` model.

## Raise interaction

Some extraction methods call `raise` on their contained error value. The
exact current source surface still reflects the class-rooted transition state;
the future trait-based raisable contract is tracked in
[Migration status](migration-status.md).

**RESULT-ERROR-NAME.** The current failure case is `Error`.

**RESULT-E-UNCONSTRAINED.** `E` is not constrained to the current class
`Error`.
