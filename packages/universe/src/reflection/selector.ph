//! First-class dispatch selector representations.
//!
//! [`Selector`] represents canonical message selectors used for dynamic dispatch,
//! method dictionaries, and reflective calls. [`SelectorPattern`] enables pattern-matching
//! and filtering over selector families.

/// First-class dispatch selector representation.
native class Selector is Object {
  /// Constructs a selector from a string or symbol.
  ///
  /// @param value — The selector representation to parse.
  @class
  native call(_ value: Dynamic) -> Selector

  /// Coerces `value` into a canonical [`Selector`].
  ///
  /// @param value — The selector representation to coerce.
  @class
  native from(_ value: Dynamic) -> Selector

  /// Allocates a new [`Selector`] from `value`.
  ///
  /// @param value — The selector representation.
  @class
  native new(_ value: Dynamic) -> Selector

  /// The base identifier of this selector without parameter slots.
  native base -> Symbol

  /// The kind or category of selector (e.g. unary, binary, keyword).
  native kind -> Symbol

  /// Parameter slots or keyword labels comprising this selector.
  native slots -> List<Symbol>

  /// String representation of this selector.
  native toString -> String

  /// Equality check against another selector or value.
  ///
  /// @param other — The value to compare against.
  native ==(_ other: Dynamic) -> Bool

  /// Hash code for this selector.
  native hash -> Int
}

/// Pattern for matching selectors by name, arity, or slot structure.
native class SelectorPattern is Object {
  /// Constructs a selector pattern from `value`.
  ///
  /// @param value — Pattern specification.
  @class
  native call(_ value: Dynamic) -> SelectorPattern

  /// Coerces `value` into a [`SelectorPattern`].
  ///
  /// @param value — Pattern specification.
  @class
  native from(_ value: Dynamic) -> SelectorPattern

  /// Allocates a new [`SelectorPattern`] from `value`.
  ///
  /// @param value — Pattern specification.
  @class
  native new(_ value: Dynamic) -> SelectorPattern

  /// Base symbol pattern.
  native base -> Symbol

  /// Matches `other` selector against this pattern.
  ///
  /// @param other — The selector to match against.
  /// @returns `true` if `other` satisfies this pattern; otherwise `false`.
  native matches(_ other: Dynamic) -> Bool

  /// String representation of this pattern.
  native toString -> String

  /// Equality comparison.
  ///
  /// @param other — The value to compare against.
  native ==(_ other: Dynamic) -> Bool

  /// Hash code for this pattern.
  native hash -> Int
}

export Selector
export SelectorPattern
