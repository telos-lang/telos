# Planned Telosdoc — foundational control and scalar types

These declarations are ubiquitous but conceptually smaller than the P0 type/object model. Their comments should be compact and exact.

## `Error`

````telos
/// The base class of catchable Telos errors.
///
/// An `Error` represents a failure that may be raised and handled by Telos
/// error-handling constructs. Error subclasses distinguish specific failure
/// categories, while an instance may carry a message and causal context.
///
/// Use [`Result`] when failure is an expected recoverable outcome that should
/// remain explicit in the return type. Raise an `Error` when control should
/// leave the current operation through Telos's error-handling mechanism.
native base class Error is Object {
  /// Human-readable description of this error.
  native message -> String

  /// Raises this error and transfers control to the nearest matching handler.
  native raise() -> Dynamic
  ...
}
````

Editorial intent: the `Error` / `Result` distinction is more useful than listing internal metadata fields such as displaced payloads in the type summary.

## `Ordering`

````telos
/// The outcome of a three-way comparison.
///
/// `Less`, `Equal`, and `Greater` describe an ordered pair. `Unordered`
/// represents a pair for which no ordering relation is defined, such as
/// comparisons involving values that do not participate in a total order.
///
/// [`PartialOrd`] may produce any of the four cases. [`Ord`] requires that
/// comparisons never produce `Unordered`.
export const native data Ordering {
  /// The left operand is strictly less than the right.
  Less

  /// The operands compare equal.
  Equal

  /// The left operand is strictly greater than the right.
  Greater

  /// The operands have no defined ordering relation.
  Unordered
}
````

## `Unit`

````telos
/// The type with one value, written `()`.
///
/// `Unit` is the empty tuple type `Tuple<>`. It carries no informative
/// payload and is commonly used as the result of an operation performed only
/// for its effects.
export intrinsic type Unit = Tuple<>
````

## `Bool`

````telos
/// The closed two-value truth type.
///
/// `Bool` has exactly the values `true` and `false`, represented by the
/// variants `Bool::True` and `Bool::False`.
///
/// Boolean operators and conditions use these truth values. Explicit
/// conversion through `Bool(value)` applies Telos's documented truthiness
/// rules rather than changing the set of boolean values.
export const native data Bool {
  /// Truth.
  True

  /// Falsehood.
  False
}
````

## Editorial rules

- `Error` should explain raised control flow versus `Result`-based recoverable return values.
- `Ordering` should make `Unordered` explicit because it is the key semantic distinction between `PartialOrd` and `Ord`.
- `Unit` needs only its one-value/empty-tuple relationship and normal use as an effect-only result.
- `Bool` does not need a tutorial on conditionals; its important semantic facts are closed cardinality and the relationship between source literals and variants.
- Do not mention immediate VM representation for `Bool` or zero-bit physical representation for `Unit`; those are implementation freedoms.