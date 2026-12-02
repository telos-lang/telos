# WIP — `Option<T>` and `Result<T, E>`

**Targets:**

- `packages/universe/src/option.telos`
- `packages/universe/src/result.telos`

**Status:** first production-shaped draft

## `Option<T>`

### Module comment

````telos
//! Optional values and explicit absence.
//!
//! [`Option<T>`] represents either a present `T` value or absence. It is the
//! standard surface representation of absence in Telos.
````

### Declaration comment

````telos
/// Represents a value that may be present or absent.
///
/// `Option<T>` is either `Some(value)`, containing a value of type `T`, or
/// `None`, representing absence.
///
/// Use `Option` when absence is an expected part of an operation's result:
/// a lookup may have no match, a collection may be empty, or a value may be
/// intentionally omitted.
///
/// Telos does not expose a general-purpose `null`, `nil`, or `undefined` value
/// for surface absence.
///
/// Most transformations operate only on `Some` and propagate `None` without
/// invoking their callback.
///
/// ## `Option` or `Result`?
///
/// Use `Option` when only presence versus absence matters. Use [`Result`] when
/// the unsuccessful case should preserve an explanation or error value.
///
/// @typeparam T — Type of the value carried by `Some`.
export const native data Option<T> {
  /// A present value.
  Some(_ value: T)

  /// Absence.
  None
}
````

### `map`

````telos
/// Transforms the present value without changing absence.
///
/// The callback is invoked only for `Some`; `None` propagates without
/// invoking `f`.
map<U>(_ f: (T) -> U) -> Option<U>
````

### `flatMap`

````telos
/// Chains another optional computation after a present value.
///
/// The callback is invoked only for `Some`, and its returned `Option` is used
/// directly. Use this instead of `map` when the callback may itself produce
/// `None`.
flatMap<U>(_ f: (T) -> Option<U>) -> Option<U>
````

### `unwrapOr` / `unwrapOrElse`

````telos
/// Returns the present value, or `default` when this option is `None`.
///
/// `default` is evaluated before the call. Use `unwrapOrElse` when fallback
/// computation should occur only for `None`.
unwrapOr(_ default: T) -> T

/// Returns the present value, or lazily computes a fallback for `None`.
unwrapOrElse(_ fallback: () -> T) -> T
````

### `unwrap`

````telos
/// Returns the present value.
///
/// Use `unwrap` only when surrounding logic guarantees that this option is
/// `Some`. Prefer `match`, `unwrapOr`, or `unwrapOrElse` when absence is an
/// expected case.
///
/// @raises ArgumentError — When this option is `None`.
unwrap -> T
````

### `okOr` / `okOrElse`

````telos
/// Converts this option to a `Result`, using `err` for absence.
///
/// `Some(value)` becomes `Ok(value)` and `None` becomes `Error(err)`.
okOr<E>(_ err: E) -> Result<T, E>

/// Converts this option to a `Result`, lazily computing the error for absence.
okOrElse<E>(_ error: () -> E) -> Result<T, E>
````

### Documentation cleanup opportunity

The current `Option` implementation contains many correct but repetitive multi-paragraph member comments. During eventual production migration, preserve detailed comments only where evaluation timing, callback invocation, flattening, propagation, or failure behavior is non-obvious. Obvious boolean queries such as `isSome`/`isNone` can remain compact.

---

## `Result<T, E>`

### Module comment

````telos
//! Recoverable success and failure outcomes.
//!
//! [`Result<T, E>`] keeps recoverable failure explicit in a return value:
//! `Ok(T)` represents success and `Error(E)` preserves the failure value.
````

### Declaration comment

````telos
/// Represents the outcome of an operation that may succeed or fail.
///
/// `Result<T, E>` is either `Ok(value)`, containing a successful value of
/// type `T`, or `Error(error)`, containing a recoverable failure value of
/// type `E`.
///
/// Use `Result` when callers are expected to handle failure as part of normal
/// control flow and the failure carries useful information.
///
/// Success-side transformations such as `map` and `andThen` operate on `Ok`
/// and propagate `Error` without invoking their callback. Error-side
/// transformations such as `mapErr` do the inverse.
///
/// ## `Result` or raised `Error`?
///
/// Keep failure in `Result` while it remains an expected recoverable outcome
/// that callers should inspect or transform. Raise an [`Error`] when control
/// should leave the current operation through Telos's error-handling
/// mechanism.
///
/// Use [`Option`] instead when only presence or absence matters.
///
/// @typeparam T — Type of the value carried by `Ok`.
/// @typeparam E — Type of the value carried by `Error`.
export const native data Result<T, E> {
  /// A successful outcome.
  Ok(_ value: T)

  /// A recoverable failure.
  Error(_ error: E)
}
````

### `map`

````telos
/// Transforms the successful value while preserving errors.
///
/// The callback is invoked only for `Ok`.
map<U>(_ f: (T) -> U) -> Result<U, E>
````

### `mapErr`

````telos
/// Transforms the failure value while preserving success.
///
/// The callback is invoked only for `Error`.
mapErr<F>(_ f: (E) -> F) -> Result<T, F>
````

### `andThen`

````telos
/// Chains another result-producing operation after success.
///
/// The callback is invoked only for `Ok`, and its returned `Result` is used
/// directly. An existing `Error` propagates unchanged.
andThen<U>(_ f: (T) -> Result<U, E>) -> Result<U, E>
````

### `orElse`

````telos
/// Chains an alternative result-producing operation after failure.
///
/// The callback is invoked only for `Error`; an existing `Ok` propagates
/// unchanged.
orElse<F>(_ f: (E) -> Result<T, F>) -> Result<T, F>
````

### `unwrap`

````telos
/// Returns the successful value or raises the contained failure value.
///
/// Use `unwrap` only when success is guaranteed by surrounding logic or when
/// the current boundary intentionally converts a recoverable result into
/// raised error control flow.
///
/// When this result is `Error(error)`, `error.raise()` is invoked.
unwrap -> T
````

### `unwrapErr`

````telos
/// Returns the failure value.
///
/// When this result is `Ok`, a fresh generic `Error` is raised.
unwrapErr -> E
````

`expect` and `expectErr`, rather than the bare unwrap operations, construct
`UnwrapError` values carrying caller-supplied diagnostic context.

## Cross-type decision rule

```text
Option<T>
  success-like case + absence
  no failure explanation required

Result<T,E>
  success + recoverable failure value
  caller should decide how to handle the failure

raised Error
  control leaves the current operation through error handling
```

## Review flags

- `UNWRAP-CURRENT-RESOLVED`: current source has three distinct extraction-failure behaviors: `Option.unwrap` raises `ArgumentError`; `Result.unwrap` raises the contained error value; `Result.unwrapErr` raises a fresh generic `Error` on `Ok`; `expect`/`expectErr` construct `UnwrapError`.
- `CHECK-ERROR-LINK`: `Error` is a variant name inside `Result` and also a base error class elsewhere; verify link syntax can disambiguate references to the class.
- `CHECK-HASH-CONFORMANCE`: current `Option.hash`/`Result.hash` surfaces should be reviewed against capability-gated `Hash`; do not document unconditional hashability without evidence.
- `NO-TRIVIAL-EXAMPLE`: omit construction-only examples. If examples are later added, demonstrate transformation/propagation or conversion between `Option` and `Result`.