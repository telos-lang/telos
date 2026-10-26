# F-006: duplicate `AnnotationUnsupported` and a cascade `TypeMismatch`

**Status:** open, minor.
**Index:** [README](../README.md).

## Symptom

The F-005 repro (`repro/src/lib.ph`) reports:

- `AnnotationUnsupported` (`typed remainder syntax ...`) twice at the same range, `CopyRange { start: 66, end: 72 }`;
- `TypeMismatch: static definition body has kind a non-type value, expected Type` at `CopyRange { start: 60, end: 73 }`, the alias body `Pack2<***: T>`.

Source: `repro_check2.log` (scratchpad).

## Analysis

- The duplicate is consistent with the same remainder diagnostic being published from two passes over the alias: once while analyzing the type alias body, and again while analyzing the static definition body. Not verified; the emitting sites were not traced.
- The `TypeMismatch` is a cascade. The alias body was already rejected, so the kind check for the body (`non-type value`) adds noise. It is expected to be suppressed when a causal diagnostic already covers the body.

## Next steps

1. Trace the two emission paths for the remainder diagnostic (start from `phalcom-semantic/src/types/annotation.rs` around line 1628 and `phalcom-semantic/src/checker/static_body.rs`).
2. Deduplicate so one diagnostic per source range is published.
3. Suppress the `TypeMismatch` cascade when the body carries an error diagnostic.
4. Add a regression test that asserts exactly one `AnnotationUnsupported` and no `TypeMismatch` for the repro.
