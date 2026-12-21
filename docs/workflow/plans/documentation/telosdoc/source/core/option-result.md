# Planned Telosdoc — `Option` and `Result`

These types are used constantly, so their top-level comments should teach selection and propagation semantics without becoming method catalogs.

## `Option<T>`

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
/// Telos does not use a general-purpose `null` or `nil` value for surface
/// absence.
///
/// ## Working with an option
///
/// Transformations such as `map` act on `Some` and propagate `None` without
/// invoking their callback. Use `andThen` when the callback itself returns an
/// `Option`, and use `match` when both cases need explicit behavior.
///
/// ```telos
/// let configured: Option<Int> = Option::Some(9000)
/// let port = configured.unwrapOr(8080)
/// ```
///
/// Use [`Result`] instead when the absent/failing case needs to preserve an
/// explanation or error value.
///
/// @typeparam T — Type of the value carried by `Some`.
export const native data Option<T> {
  /// A present value.
  Some(_ value: T)

  /// Absence.
  None
}
````

### High-value member comments

````telos
/// Transforms the present value without changing absence.
///
/// The callback is invoked only for `Some`; `None` is returned unchanged.
map<U>(_ f: (T) -> U) -> Option<U>

/// Chains another optional computation after a present value.
///
/// The callback is invoked only for `Some`, and its `Option` result is
/// returned directly. Use this instead of `map` when the callback may itself
/// produce `None`.
andThen<U>(_ f: (T) -> Option<U>) -> Option<U>

/// Extracts the present value.
///
/// Use this only when presence is guaranteed by surrounding logic. Prefer
/// `match`, `unwrapOr`, or `unwrapOrElse` when absence is expected.
unwrap -> T
````

## `Result<T, E>`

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
/// ## Working with a result
///
/// Success-side transformations such as `map` operate on `Ok` and propagate
/// `Error` unchanged. `andThen` sequences another result-producing operation
/// and short-circuits on the first error. `mapErr` transforms only the error
/// side.
///
/// ```telos
/// let input: Result<Int, String> = Result::Ok(21)
/// let doubled = input.map(|value| value * 2)
/// // Result::Ok(42)
/// ```
///
/// Use [`Option`] when only presence or absence matters and no failure value
/// needs to be preserved.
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

### High-value member comments

````telos
/// Transforms the successful value while preserving errors.
///
/// The callback is invoked only for `Ok`.
map<U>(_ f: (T) -> U) -> Result<U, E>

/// Chains another result-producing operation after success.
///
/// The callback is invoked only for `Ok`; an existing `Error` is propagated
/// unchanged.
andThen<U>(_ f: (T) -> Result<U, E>) -> Result<U, E>

/// Extracts the successful value or raises the contained error.
///
/// Use this when failure is no longer recoverable at the current boundary or
/// has already been ruled out. Prefer `match`, `map`, or `andThen` while
/// failure remains part of normal control flow.
unwrap -> T
````

## Editorial notes

- The top-level comments should explain `Option` versus `Result`; that choice is more useful than listing every combinator.
- Avoid repeating `@param` documentation for `Some(value)` and `Ok(value)` when “present value” or “successful outcome” already carries the meaning.
- Keep extraction guidance close to `unwrap`; it is a convenience with a meaningful failure-policy implication.
- Examples should demonstrate chaining and defaulting, not just construction.