# WIP — `Error`, `Unit`, and `Bool`

**Targets:**

- `packages/universe/src/diagnostic/error.telos`
- `packages/universe/src/unit.telos`
- `packages/universe/src/bool.telos`

**Status:** first production-shaped draft

## `Error`

### Module comment

````telos
//! Catchable errors and core runtime failure categories.
//!
//! [`Error`] is the base class of failures that participate in Telos's
//! raised-error handling mechanism.
````

### Declaration comment

````telos
/// The base class of catchable Telos errors.
///
/// Raising an `Error` transfers control to the nearest matching error handler.
/// Error subclasses distinguish failure categories, while an instance may
/// carry a human-readable message and additional causal or diagnostic context.
///
/// ## `Error` or `Result`?
///
/// Use [`Result`] when failure is an expected recoverable outcome that should
/// remain explicit in the return type. Raise an `Error` when control should
/// leave the current operation through Telos's error-handling mechanism.
native base class Error is Object {
  /// Human-readable description of this error.
  native message -> String

  /// Symbolic classification of this error, when one is available.
  ///
  /// Error kinds provide a machine-readable condition such as `#range`,
  /// `#type`, or `#useAfterClose` without requiring a distinct error subclass
  /// for every condition. Reading the property returns `None` when unset.
  kind=(_) via mut _kind

  /// Explicit causal error chained beneath this error, when present.
  ///
  /// Reading the property returns `None` when no cause is attached.
  cause=(_) via mut _cause

  /// Outcome displaced when cleanup supersedes a body outcome, when present.
  ///
  /// Reading the property returns `None` when no displaced payload exists.
  displaced=(_) via mut _displaced

  /// Raises this error and transfers control to the nearest matching handler.
  native raise() -> Dynamic
  ...
}
````

### Construction comments

````telos
/// Creates an error without a message.
init Self() { ... }

/// Creates an error with `msg` as its human-readable description.
init Self(_ msg) { ... }
````

`kind`, `cause`, and `displaced` are accepted public concepts. Keep their storage (`_kind`, `_cause`, `_displaced`) and initialization mechanics out of the type summary:

- `kind` is a symbolic machine-readable error classification;
- `cause` is the single user-visible causal chain;
- `displaced` records the independent failure superseded by a raising cleanup under the accepted `ensure` rule.

A future diagnostics redesign may replace this representation, but current Telosdoc should document the currently ratified surface rather than pre-document a planned migration.

---

## `Unit`

### Module + declaration

````telos
//! The one-valued `Unit` type.
//!
//! [`Unit`] is the empty tuple type and is commonly used when an operation
//! completes without producing an informative result value.

/// The type with exactly one value, written `()`.
///
/// `Unit` is the empty tuple type `Tuple<>`. It carries no informative
/// payload and is commonly used as the result of an operation performed only
/// for its effects.
export intrinsic type Unit = Tuple<>
````

Do not say “zero informative bits” in public Telosdoc. The one-value semantic property is stable; physical bit width is not.

---

## `Bool`

### Module comment

````telos
//! Boolean truth values and boolean operations.
//!
//! [`Bool`] is the closed two-variant truth type with the values `true` and
//! `false`.
````

### Declaration comment

````telos
/// The closed two-value truth type.
///
/// `Bool` has exactly the values `true` and `false`, represented by the
/// variants `Bool::True` and `Bool::False`.
///
/// Boolean operators and conditions use these truth values. Explicit
/// conversion through `Bool(value)` applies Telos's truthiness rules; it does
/// not introduce additional boolean values.
export const native data Bool {
  /// Truth.
  True

  /// Falsehood.
  False
}
````

### `Self()`

````telos
/// Returns the default boolean value, `false`.
native Self() -> Bool
````

### `Self(value)`

````telos
/// Converts `value` to `Bool` using Telos truthiness.
native Self(_ value: Dynamic) -> Bool
````

### `parse`

````telos
/// Parses the exact lowercase strings `true` and `false`.
///
/// @returns The corresponding boolean, or `BoolParseError` for any other
/// text.
Self.parse(_ text: Dynamic) -> Result<Bool, BoolParseError>
````

### Boolean operators

````telos
/// Returns `true` only when both operands are true.
native and(_ other: Bool) -> Bool

/// Returns `true` when either operand is true.
native or(_ other: Bool) -> Bool

/// Returns the opposite truth value.
const native not -> Bool
````

### Branch helpers

The accepted/runtime contract is callable-based even though current source signatures are broadly `Dynamic`:

````telos
/// Invokes `thenValue` as a zero-argument callable when this value is `true`.
///
/// @returns `Some(result)` for the taken branch or `None` when this value is
/// `false`.
native ifTrue(_ thenValue: Dynamic) -> Dynamic

/// Invokes `otherwise` as a zero-argument callable when this value is `false`.
///
/// @returns `Some(result)` for the taken branch or `None` when this value is
/// `true`.
native ifFalse(_ otherwise: Dynamic) -> Dynamic

/// Invokes exactly one of the two zero-argument branch callables and returns
/// that branch's result directly.
native ifTrue(_ thenValue: Dynamic, ifFalse: Dynamic) -> Dynamic
````

The production source surface should eventually express the callable/Option typing more precisely. Until then, Telosdoc should describe actual branch semantics without claiming arbitrary non-callable values are accepted.

## Review flags

- `CHECK-ERROR-EXPORT`: confirm how the base `Error` is exported/re-exported before writing cross-module links that assume its canonical documentation path.
- `ERROR-METADATA-RESOLVED`: accepted TDR-0062 makes `kind`, `cause`, and `displaced` user-visible current Error concepts; future planned diagnostics may supersede them later.
- `CHECK-BOOL-TRUTHINESS`: link to the canonical truthiness rules once the appropriate developer-facing page exists.
- `CHECK-BOOL-HASH`: as with `Object`, do not infer actual `Hash` conformance merely from an inherent `hash` member.
- `SOURCE-BRANCH-SIGNATURE`: runtime and accepted sacred-selector semantics require zero-argument branch callables and one-armed Option lifting; current `Dynamic` source signatures are too broad and should be reconciled before production promotion.
- `NO-VM-IMMEDIATE`: remove the current VM-immediate representation note from public module documentation.