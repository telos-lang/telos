//! Pseudorandom number generator abstraction and core algorithms.
//!
//! Defines the [`Generator`] trait providing deterministic 64-bit word extraction,
//! uniform integer and float sampling, buffer filling, element choice, and list shuffling.

/// Explicit deterministic state protocol for random bit generators.
///
/// A word is an `Int` in the range `0..<2^64`. Derived operations do not
/// cache bits or bytes between calls; results and consumption order form
/// part of a generator's strict replay contract.
trait Generator {
  /// Generates the next pseudo-random 64-bit unsigned integer word.
  nextU64 -> Int

  /// Consumes one word and returns `true` if its most significant bit is set.
  nextBool -> Bool { (self.nextU64 >> 63) != 0 }

  /// Consumes one word and maps its top 53 bits to an exact IEEE binary64 float in `[0, 1)`.
  nextFloat -> Float { Float.new(self.nextU64 >> 11) / 9007199254740992.0 }

  /// Consumes until the binary64 grid draw is non-zero, producing a value in the open interval `(0, 1)`.
  openUnit -> Float {
    let mut value = self.nextFloat
    while value == 0.0 { value = self.nextFloat }
    value
  }

  /// Samples an integer uniformly in `0..<upper` using unbiased rejection sampling.
  ///
  /// @param upper — Exclusive upper bound (must be positive).
  /// @returns Unbiased pseudo-random integer.
  /// @raises ArgumentError — When `upper` is less than or equal to 0.
  nextInt(below upper: Int) -> Int {
    if upper <= 0 { ArgumentError.new("Generator.nextInt: upper bound must be positive").raise() }
    if upper == 1 { return 0 }
    let bits = (upper - 1).bitLength
    let words = (bits + 63) ~/ 64
    let headBits = bits - ((words - 1) * 64)
    let mut candidate = upper
    while candidate >= upper {
      candidate = self.nextU64
      if headBits < 64 { candidate = candidate & ((1 << headBits) - 1) }
      let mut index = 1
      while index < words {
        candidate = (candidate << 64) | self.nextU64
        index = index + 1
      }
    }
    candidate
  }

  /// Samples an integer uniformly in `lower..<upper`.
  ///
  /// @param lower — Inclusive lower bound.
  /// @param upper — Exclusive upper bound.
  /// @returns Unbiased pseudo-random integer in `[lower, upper)`.
  /// @raises ArgumentError — When `upper <= lower`.
  nextInt(from lower: Int, below upper: Int) -> Int {
    if upper <= lower { ArgumentError.new("Generator.nextInt: upper bound must be greater than lower bound").raise() }
    lower + self.nextInt(below: upper - lower)
  }

  /// Fills the supplied `out` buffer with big-endian pseudo-random bytes.
  ///
  /// @param out — Destination [`Bytes`] buffer.
  fill(_ out: Bytes) -> Unit {
    let mut offset = 0
    while offset < out.size {
      let word = self.nextU64
      let mut index = 0
      while index < 8 and offset < out.size {
        out.set(offset, (word >> (56 - index * 8)) & 255)
        offset = offset + 1
        index = index + 1
      }
    }
    ()
  }

  /// Returns a new [`Bytes`] buffer filled with deterministic pseudo-random bytes.
  ///
  /// @param count — Number of bytes to generate.
  /// @returns Fresh [`Bytes`] buffer.
  /// @raises ArgumentError — When `count` is negative.
  bytes(_ count: Int) -> Bytes {
    if count < 0 { ArgumentError.new("Generator.bytes: count must be non-negative").raise() }
    let out = Bytes.new(count)
    self.fill(out)
    out
  }

  /// Uniformly selects a random element from `values`.
  ///
  /// @typeparam T — Element type.
  /// @param values — List of candidates.
  /// @returns `Some(element)` or `None` if `values` is empty.
  choose<T>(_ values: List<T>) -> Option<T> {
    if values.size == 0 { return Option<T>::None }
    if values.size == 1 { return Option<T>::Some(values.at(0)) }
    Option<T>::Some(values.at(self.nextInt(below: values.size)))
  }

  /// Shuffles `values` in-place using descending Fisher–Yates shuffle.
  ///
  /// @typeparam T — Element type.
  /// @param values — List to shuffle in place.
  shuffle<T>(_ values: List<T>) -> Unit {
    if values.size <= 1 { return () }
    let mut index = values.size - 1
    while index > 0 {
      let other = self.nextInt(below: index + 1)
      values.swap(first: index, second: other).unwrap
      index = index - 1
    }
    ()
  }
}

export Generator
