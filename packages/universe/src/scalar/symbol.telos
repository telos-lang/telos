//! First-class symbol and identifier scalar type.
//!
//! [`Symbol`] represents interned, immutable identifier values with fast equality
//! comparisons and hashing.

/// First-class interned symbol scalar value.
native primitive class Symbol is Object {
  /// String representation of this symbol.
  native toString -> String

  /// Fast hash code.
  native hash -> Int

  /// Indicates whether this symbol represents a message selector.
  native isSelector -> Bool

  /// Indicates whether this symbol represents a selector pattern.
  native isSelectorPattern -> Bool

  /// Reifies or interns a symbol from `value`.
  ///
  /// @param value — String or symbol literal.
  @class
  native primitive new(_ value: Dynamic) -> Symbol
}
