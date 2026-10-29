//! Numeric scalar abstract base class.
//!
//! [`Number`] is the abstract root class for numeric types in Telos, defining
//! arithmetic operators, comparisons, conversions, and hashing.

/// Abstract base class for numeric scalar values.
native primitive class Number is Object {
  /// Addition operator.
  ///
  /// @param other — The number to add.
  native primitive +(_ other: Number) -> Self

  /// Subtraction operator.
  ///
  /// @param other — The number to subtract.
  native primitive -(_ other: Number) -> Self

  /// Multiplication operator.
  ///
  /// @param other — The number to multiply with.
  native primitive *(_ other: Number) -> Self

  /// Division operator returning a floating-point result.
  ///
  /// @param other — The divisor.
  native primitive /(_ other: Number) -> Float

  /// Modulo remainder operator.
  ///
  /// @param other — The modulus divisor.
  native primitive %(_ other: Number) -> Self

  /// Truncating integer division operator.
  ///
  /// @param other — The divisor.
  native primitive ~/(_ other: Number) -> Self

  /// Exponentiation operator.
  ///
  /// @param other — The exponent.
  native **(_ other: Number) -> Self

  /// Less-than comparison.
  ///
  /// @param other — Number to compare against.
  native <(_ other: Number) -> Bool

  /// Less-than-or-equal comparison.
  ///
  /// @param other — Number to compare against.
  native <=(_ other: Number) -> Bool

  /// Greater-than comparison.
  ///
  /// @param other — Number to compare against.
  native >(_ other: Number) -> Bool

  /// Greater-than-or-equal comparison.
  ///
  /// @param other — Number to compare against.
  native >=(_ other: Number) -> Bool

  /// Three-way bilateral comparison against `other`.
  ///
  /// @param other — Number to compare against.
  native primitive compare(_ other: Number) -> Ordering

  /// Unary plus operator.
  native + -> Self

  /// Unary negation operator.
  native - -> Self

  /// Integer hash code.
  native hash -> Int

  /// String formatting.
  native toString -> String

  /// Direct instantiation of the abstract base class is disallowed.
  @class
  native new() -> Never

  /// Direct instantiation of the abstract base class is disallowed.
  @class
  native new(_ value: Dynamic) -> Never
}

export Number
