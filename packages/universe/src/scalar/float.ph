//! IEEE 754 double-precision binary floating-point scalar type.
//!
//! [`Float`] represents 64-bit IEEE 754 floating-point values, providing mathematical
//! functions, rounding modes, special value queries, and total ordering.

from .number import Number
from universe.text.errors import FloatParseError

/// IEEE 754 double-precision (binary64) floating-point scalar type.
native primitive class Float is Number {
  /// Machine epsilon for 64-bit floating-point numbers.
  @class
  native epsilon -> Float

  /// Smallest positive subnormal value.
  @class
  native minPositiveSubnormal -> Float

  /// Smallest positive normal value.
  @class
  native minNormal -> Float

  /// Maximum finite representable value.
  @class
  native maxFinite -> Float

  @class
  native new() -> Float

  @class
  native new(_ value: Dynamic) -> Float

  @class
  internal native rawParse(_ text: String) -> Option<Float>

  /// Parses a floating-point number from text.
  ///
  /// @param text — String representation of float to parse.
  @class
  parse(_ text) -> Result<Float, FloatParseError> {
    let s = text.toString
    let opt = Float.rawParse(s)
    if opt.isSome {
      return Result::Ok(opt.unwrap)
    }
    Result::Error(FloatParseError.new("Invalid float string: " + s))
  }

  /// Absolute value.
  native abs -> Float

  /// Sign of this float (-1, 0, or 1).
  native sign -> Int

  /// Largest integer less than or equal to this float.
  native floor -> Int

  /// Smallest integer greater than or equal to this float.
  native ceil -> Int

  /// Integer obtained by discarding fractional digits toward zero.
  native truncated -> Int

  /// Nearest integer rounding half to even.
  native rounded -> Int

  /// Exact integer conversion, raising an error if not an integer or non-finite.
  native toIntExact -> Int

  /// Indicates whether this float has zero fractional part and is finite.
  native isInteger -> Bool

  /// Indicates whether this float is Not-a-Number (NaN).
  native isNaN -> Bool

  /// Indicates whether this float is a finite number (not NaN or infinity).
  native isFinite -> Bool

  /// Indicates whether this float is positive or negative infinity.
  native isInfinite -> Bool

  /// Indicates whether this float is a normal number.
  native isNormal -> Bool

  /// Indicates whether this float is subnormal.
  native isSubnormal -> Bool

  /// Indicates whether this float represents positive zero (`+0.0`).
  native isPositiveZero -> Bool

  /// Indicates whether this float represents negative zero (`-0.0`).
  native isNegativeZero -> Bool

  /// Next representable float toward positive infinity.
  native nextUp -> Float

  /// Next representable float toward negative infinity.
  native nextDown -> Float

  /// Unit in the last place (spacing to next value).
  native ulp -> Float

  /// IEEE 754-2008 total ordering comparison.
  ///
  /// @param other — Float to compare against.
  native totalCompare(_ other: Float) -> Ordering

  /// Fused multiply-add with a single final rounding: `(self * multiplier) + addend`.
  ///
  /// @param multiplier — Float factor.
  /// @param addend — Float term.
  native fma(_ multiplier: Float, _ addend: Float) -> Float

  /// Return this value's magnitude with the sign bit copied from `sign`.
  ///
  /// @param sign — Float providing the sign bit.
  native copySign(_ sign: Float) -> Float

  /// Scale by an integer power of two, following IEEE overflow/underflow rules.
  ///
  /// @param exponent — Power of two integer exponent.
  native scalePow2(_ exponent: Int) -> Float
}

export Float
