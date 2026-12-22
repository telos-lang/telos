# ADR: Trait-Based `Display` and `Debug` Formatting with `DebugFormatter`

> **Future Location:** `docs/decisions/accepted/display-and-debug-traits.md`
> **Status:** Accepted
> **Date:** 2026-12-22

## Context

`Object#toString -> String` currently serves as Telos's universal stringification hook. Because it is an open inherent method on `Object`, it forces intermediate `String` allocations on nested structures, requires mutable VM `*_tostring_pristine` flags to avoid slow dynamic sends on scalars, and conflates user-facing text with developer-facing debug inspection.

## Decision

1. **Split into two prelude traits (`universe.text.format`)**:
   - `trait Display` with required `format(_ writer: TextWriter) -> Unit` and defaulted `toString -> String`.
   - `trait Debug` with required `debugFormat(_ formatter: DebugFormatter) -> Unit` and defaulted `toDebug -> String`.
2. **Structured `DebugFormatter`**: Give `Debug` a layout- and token-aware builder (`struct`, `tuple`, `list`, `map`, `set`, `writeToken`) so user types automatically gain indentation, width wrapping, depth cutoffs, cycle detection, and ANSI syntax highlighting in `pprint`, `epprint`, `dbg`, and `\(x:#?)`.
3. **Auto-derivation & fallback**: Auto-derive `Debug` for `data` and `enum` declarations; provide VM structural debug fallback for plain `class`es without explicit `impl Debug`. Keep `Display` opt-in for user types while providing built-in `Display` conformances for scalars, text, time, errors, ranges, vectors, and conditional conformances for core collections (`List`, `Array`, `Map`, `Set`, `Option`, `Result`, `Tuple`, etc.).
4. **Heterogeneous per-argument checking & `Dynamic` fallback**: `print`/`eprint`/interpolation resolve `Display` witnesses independently per argument (zero existential boxing). At the `Dynamic` boundary, runtime dispatch checks `Display` -> falls back to `Debug` -> falls back to VM structural renderer.
5. **Deprecated transition bridge**: Keep `Object#toString` temporarily marked with `@deprecated` so non-`Display` callers receive a warning during migration rather than an immediate hard break; retire all `*_tostring_pristine` VM flags once canonical witnesses take over.

## Consequences

- **Positive**: Zero-allocation streaming into buffers and sinks; compile-time safety against accidentally printing internal/secret types to user output; eliminates `*_tostring_pristine` VM hacks; seamless `Debug` ergonomics for prototyping.
- **Negative**: Requires migrating existing Universe and test `toString` implementations to `impl Display` / `impl Debug`.
