# ADR: Interpolation Format Specifiers, Sink Fusion, `@deprecated`, and Minimal Linting Foundation

> **Future Location:** `docs/decisions/accepted/interpolation-fusion-and-lint-foundation.md`
> **Status:** Accepted
> **Date:** 2026-12-22

## Context

String interpolation in Telos currently relies on `toString` and string concatenation. Upgrading interpolation to `Display`/`Debug` with compile-time format specifiers (`\(pi:.2)`, `\(id:#06x)`, `\(u:#?)`) removes the need for a Rust-style `format!` prelude macro while enabling zero-allocation fusion into `print`, `eprint`, and `TextWriter#write`. Separately, deprecating `Object#toString` / `System.print` and warning on `dbg(...)` in `--release` builds require a clean, extensible warning/deprecation foundation.

## Decision

1. **Compile-time format specifiers in interpolation**: Support optional top-level `:` inside `\(expr:spec)` (`[[fill]align][sign][#][0][width][.precision][type]`) backed by canonical formatting traits (`Display`, `Debug`, `LowerHex`, `UpperHex`, `Binary`, `Octal`, `LowerExp`, `UpperExp`). Expressions containing bare `:` wrap in parens.
2. **Zero-allocation sink fusion**: Lower standalone interpolation to `InvokeIntrinsic(FormatInterpolated)` (single `String` allocation) and fuse `print("...\(x)")`, `eprint("...\(x)")`, and `writer.write("...\(x)")` directly into `PrintFused`/`EprintFused`/`WriteFused` (zero intermediate `String` allocation).
3. **`@deprecated` attribute**: Add `@deprecated` / `@deprecated("msg")` / `@deprecated(message:, replacement:)` across all declaration and member targets, stored in semantic metadata and canonical artifacts, emitting `LintCode::Deprecated` warnings and LSP `DiagnosticTag::DEPRECATED` strikethrough + hover notices. First consumers: `Object#toString`, `System.print`, `System.write`.
4. **Minimal linting foundation**: Introduce `LintCode { Deprecated, DbgInRelease }` in `telos-semantic` emitting `DiagnosticSeverity::Warning` through existing `SemanticDiagnostic` pipelines. Explicitly defer `@allow`/`@deny` attributes and lint configuration files to a future dedicated linting plan under `docs/workflow/plans/`.

## Consequences

- **Positive**: Rust-level zero-allocation formatting with modern interpolation ergonomics; clean deprecation migration path with first-class IDE feedback; a small, non-disruptive linting foundation ready for future expansion.
- **Negative**: Adds parser lookahead for top-level `:` inside interpolation holes and requires semantic artifact schema updates for `DeprecationInfo` and `FormatSpec`.
