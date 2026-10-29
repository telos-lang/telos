//! Fixed-width and arbitrary-precision integer scalar type.
//!
//! [`Int`] represents 64-bit signed integer values with support for bitwise
//! operations, radix-based formatting, and string parsing.

from .number import Number
from universe.text.errors import IntParseError

/// Signed integer scalar type.
native primitive class Int is Number {
  /// Bitwise AND operator.
  ///
  /// @param other — Operand to AND with.
  native &(_ other: Int) -> Int

  /// Bitwise OR operator.
  ///
  /// @param other — Operand to OR with.
  native |(_ other: Int) -> Int

  /// Bitwise XOR operator.
  ///
  /// @param other — Operand to XOR with.
  native ^(_ other: Int) -> Int

  /// Bitwise NOT operator.
  native ~ -> Int

  /// Left-shift operator.
  ///
  /// @param shift — Bit count to shift left.
  native <<(_ shift: Int) -> Int

  /// Arithmetic right-shift operator.
  ///
  /// @param shift — Bit count to shift right.
  native >>(_ shift: Int) -> Int

  /// Returns the bit value at 0-based `index` (0 or 1).
  ///
  /// @param index — Bit position to inspect.
  native bitAt(_ index: Int) -> Int

  /// Number of set bits (population count).
  native bitCount -> Int

  /// Minimum number of bits needed to represent this integer.
  native bitLength -> Int

  /// Number of consecutive least-significant zero bits.
  native trailingZeros -> Int

  internal native rawToStringRadix(_ radix: Int) -> String

  @class
  internal native rawParse(_ text: String, _ radix: Int) -> Option<Int>

  @class
  native new() -> Int

  @class
  native new(_ value: Dynamic) -> Int

  /// Formats this integer in the given radix (2..36).
  ///
  /// @param radix — Number base between 2 and 36 inclusive.
  toString(radix: Int) -> String {
    self.rawToStringRadix(radix)
  }

  /// Parses an integer from text in base 10.
  ///
  /// @param text — String representation to parse.
  @class
  parse(_ text) -> Result<Int, IntParseError> {
    Int.parse(text, radix: 10)
  }

  /// Parses an integer from text in the specified radix (2..36).
  ///
  /// @param text — String representation to parse.
  /// @param radix — Number base between 2 and 36 inclusive.
  @class
  parse(_ text, radix: Int) -> Result<Int, IntParseError> {
    let s = text.toString
    let opt = Int.rawParse(s, radix)
    if opt.isSome {
      return Result::Ok(opt.unwrap)
    }
    Result::Error(IntParseError.new("Invalid integer string: " + s))
  }
}

export Int
