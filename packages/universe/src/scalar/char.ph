//! Unicode scalar value representation.
//!
//! [`Char`] represents an individual 21-bit Unicode scalar value, distinct from
//! integer codes and multi-byte string sequences.

from universe.text.substring import Substring

/// A Unicode scalar value, distinct from Int and String.
@sealed
native primitive class Char is Object {
  /// The 21-bit integer Unicode code point value.
  native primitive codePoint -> Int

  /// The UTF-8 encoded byte length of this character (1..4).
  native utf8Length -> Int

  /// String representation containing only this character.
  native toString -> String

  /// Indicates whether this character is in the ASCII range (0..127).
  native isAscii -> Bool

  /// Indicates whether this character is an ASCII decimal digit (`'0'`..`'9'`).
  native isAsciiDigit -> Bool

  /// Indicates whether this character is an ASCII alphabetic letter.
  native isAsciiAlphabetic -> Bool

  /// Indicates whether this character is an ASCII lowercase letter (`'a'`..`'z'`).
  native isAsciiLowercase -> Bool

  /// Indicates whether this character is an ASCII uppercase letter (`'A'`..`'Z'`).
  native isAsciiUppercase -> Bool

  /// Indicates whether this character is ASCII alphanumeric.
  native isAsciiAlphanumeric -> Bool

  /// Indicates whether this character is an ASCII hexadecimal digit.
  native isAsciiHexDigit -> Bool

  /// Indicates whether this character is whitespace according to Unicode rules.
  native isWhitespace -> Bool

  /// Indicates whether this character is a Unicode control character.
  native isControl -> Bool

  /// Integer hash code for this character.
  native hash -> Int

  /// Returns the simple lowercase mapping of this character.
  native simpleLowercase -> Char

  /// Returns the simple uppercase mapping of this character.
  native simpleUppercase -> Char

  /// Constructs a [`Char`] from an integer code point, or returns `None` if invalid.
  ///
  /// @param value — Unicode code point value.
  @class
  native primitive fromCodePoint(_ value: Int) -> Option<Char>

  /// Canonical Telos source representation of this character scalar.
  repr -> String {
    let cp = codePoint
    if cp == 39 { return "'\\''" }
    if cp == 92 { return "'\\\\'" }
    if cp == 10 { return "'\\n'" }
    if cp == 13 { return "'\\r'" }
    if cp == 9 { return "'\\t'" }
    if cp == 0 { return "'\\0'" }
    if cp < 32 { return "'\\u{" + cp.toString + "}'" }
    return "'" + toString + "'"
  }

  /// Searches for the first occurrence of this character in `source` from the beginning.
  ///
  /// @param source — Target substring to search within.
  findIn(_ source: Substring) -> Option<(Int, Int)> {
    self.findIn(source, 0)
  }

  /// Searches for the first occurrence of this character in `source` at or after byte offset `offset`.
  ///
  /// @param source — Target substring to search within.
  /// @param offset — Byte offset where search starts.
  findIn(_ source: Substring, _ offset: Int) -> Option<(Int, Int)> {
    if offset < 0 or offset >= source.byteCount {
      return None
    }
    let mut i = offset
    let srcLen = source.byteCount
    while i < srcLen {
      let optCh = source.decodeCharAt(i)
      match optCh {
        Option::Some(ch) => {
          if ch == self {
            return Some((i, i + ch.utf8Length))
          }
          i = i + ch.utf8Length
        }
        _ => {
          i = i + 1
        }
      }
    }
    return None
  }

  /// Searches for the first occurrence of this character in `source` at or after byte offset `from`.
  ///
  /// @param source — Target substring to search within.
  /// @param offset — Byte offset where search starts.
  findIn(_ source: Substring, from offset: Int) -> Option<(Int, Int)> {
    self.findIn(source, offset)
  }
}
