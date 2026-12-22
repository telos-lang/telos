# `@deprecated` Attribute & Minimal Linting Foundation

> **Future Location:** `docs/spec/lang/printing/deprecation-and-lints.md` *(later promoted into `docs/spec/lang/attributes/` and the dedicated linting specification)*
> **Status:** Ratified Normative Specification

## 1. Purpose & Scope Boundary

This specification defines:
1. The **`@deprecated`** language attribute—used first to bridge `Object#toString`, `System.print`, and `System.write` cleanly off the legacy surface.
2. A small, clean **linting foundation** (`LintCode` + `DiagnosticSeverity::Warning` + `telos-lsp` surfacing) that backs `@deprecated` and `dbg(...)` in `--release` builds today and scales cleanly when a future dedicated linting plan under `docs/workflow/plans/` adds `@allow`/`@deny`, lint groups, and `Archon.toml` configuration.

**Explicitly deferred to the future linting plan**: `@allow(...)`, `@warn(...)`, `@deny(...)` attributes, lint groups, and manifest-level lint configuration.

## 2. The `@deprecated` Attribute

### 2.1 Formal Syntax

```ebnf
deprecated_attr := "@deprecated" ( "(" deprecated_args? ")" )?
deprecated_args := string_literal
                 | labeled_deprecated_arg ( "," labeled_deprecated_arg )* ","?
labeled_deprecated_arg := ( "message" | "replacement" ) ":" string_literal
```

Valid forms:

```telos
@deprecated
@deprecated("Use `Display::toString` instead.")
@deprecated(message: "Object#toString is deprecated; conform to `Display` or `Debug`.")
@deprecated(replacement: "Display::toString")
@deprecated(
  message: "System.print is deprecated and will be removed.",
  replacement: "print"
)
```

Invalid forms (compile-time error `attr.invalid_args`):
- Non-literal arguments (e.g. `@deprecated(someVar)` or interpolated strings).
- Mixing positional and labeled arguments (`@deprecated("msg", replacement: "foo")`).
- Duplicate or unknown labels (`@deprecated(since: "0.1")` — reserved until versioning metadata is specified).
- Duplicate `@deprecated` attributes on the same item (`attr.duplicate`).

### 2.2 Legal Target Matrix

| AST Item | Legal? | Notes |
| :--- | :---: | :--- |
| `Class`, `Data`, `Enum`, `Trait`, `TypeAlias` | Yes | Warns on type annotations, value references, `extends`/`impl` references, and imports. |
| `Data` / `Enum` variant (`Some(...)`, `Auto`) | Yes | Warns on variant construction and pattern matches referencing the variant. |
| `Method`, `Getter`, `Setter`, `Construct`, `Index` | Yes | Warns on call sites, property reads/writes, subscript ops, and `&method` references. |
| `Field` | Yes | Warns on direct field access and synthesized `@get`/`@set` accessors. |
| Module-level `Function` (`fn`, `intrinsic fn`) | Yes | Warns on unqualified/qualified calls, imports, and `&fn` references. |
| Local `let` / `let mut` / parameter | **No** | Emits `attr.illegal_target`. |

### 2.3 Exact Emission & Non-Noise Rules
1. **Use-site warning**: Every reference to a `@deprecated` declaration, callable, variant, or field emits `LintCode::Deprecated` (`DiagnosticSeverity::Warning`) anchored to the exact `SourceRange` of the reference.
2. **Enclosing deprecated scope suppression**: References occurring inside the body or signature of another `@deprecated` declaration or callable (including self-recursion and Universe's own implementation of a deprecated member) do **not** emit `LintCode::Deprecated`.
3. **Override / trait dispatch precision**:
   - Calling `x.toString` where `x: User` conforms to `Display` resolves to `Display#toString` (not deprecated) -> **zero warning**.
   - Calling `x.toString` where `x: PlainClass` does not conform to `Display` resolves to `Object#toString` (`@deprecated`) -> **emits `LintCode::Deprecated`**.
4. **Canonical metadata**: `DeprecationInfo { message: Option<Box<str>>, replacement: Option<Box<str>> }` is exported in semantic artifacts so cross-package/cross-module callers receive identical deprecation warnings and incremental rebuilds invalidate cleanly when `@deprecated` is added or removed.

## 3. Minimal Linting Foundation

### 3.1 `LintCode` Registry (`telos-semantic/src/diagnostic.rs`)

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LintCode {
    /// Use of a declaration, callable, variant, or field marked `@deprecated`.
    Deprecated,
    /// `dbg(...)` call retained in `CompileMode::Release` or `CompileMode::Unchecked`.
    DbgInRelease,
}
```

| `LintCode` | Stable String Code | Default Severity | Trigger Phase |
| :--- | :--- | :--- | :--- |
| `LintCode::Deprecated` | `lint.deprecated` | `Warning` | Semantic checking (`telos-semantic`) |
| `LintCode::DbgInRelease` | `lint.dbg_in_release` | `Warning` | Semantic checking / lowering when `CompileMode` is `Release` or `Unchecked` |

### 3.2 Diagnostic Formatting (CLI)

```text
warning[lint.deprecated]: `Object#toString` is deprecated: Object#toString is deprecated; conform to `Display` or `Debug`.
  --> src/app.telos:12:15
   |
12 | let s = token.toString
   |               ^^^^^^^^
   |
   = help: replace with `Display::toString`

warning[lint.dbg_in_release]: `dbg(...)` call retained in release build
  --> src/checkout.telos:14:13
   |
14 | let total = dbg(price * qty) + shipping
   |             ^^^^^^^^^^^^^^^^
   |
   = help: remove `dbg(...)` or replace with structured logging before shipping
```

### 3.3 `telos-lsp` Surfacing Contract
1. **Diagnostics**:
   - Both `lint.deprecated` and `lint.dbg_in_release` publish with `DiagnosticSeverity::WARNING`.
   - `lint.deprecated` additionally attaches `DiagnosticTag::DEPRECATED` so editors render deprecated call sites with strikethrough styling.
2. **Hover**:
   - Hovering over any `@deprecated` symbol prepends a **Deprecated** notice containing `message` and `replacement` (if provided) above the symbol's doc comment.
3. **Completion**:
   - Autocomplete items resolving to `@deprecated` symbols attach `CompletionItemTag::DEPRECATED` and sort below non-deprecated candidates of equal match score.

## 4. Initial Consumers & Lifecycle in This Plan

| Symbol | Status During Migration | Final State at Plan Completion |
| :--- | :--- | :--- |
| `Object#toString` | `@deprecated(message: ..., replacement: "Display::toString")` | Retained as `@deprecated` bridge until post-transition removal milestone. |
| `System.print(_)` | `@deprecated(message: ..., replacement: "print")` | **Removed completely** in Phase 7. |
| `System.write(_)` | `@deprecated(message: ..., replacement: "print(..., terminator: \"\")")` | **Removed completely** in Phase 7. |
