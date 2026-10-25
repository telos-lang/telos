//! Uniform integer probability distribution.
//!
//! Defines [`UniformInt`] for sampling integers uniformly in the half-open range `[lower, upper)`.

from .generator import Generator
from .distribution import Distribution

/// Uniform distribution over a discrete integer range `[lower, upper)`.
data UniformInt private(_ lower: Int, _ upperExclusive: Int)

impl UniformInt {
  /// Creates a uniform integer distribution over the half-open interval `[lower, upper)`.
  ///
  /// @param lower — Inclusive lower bound.
  /// @param upper — Exclusive upper bound.
  /// @returns A [`UniformInt`] distribution.
  /// @raises ArgumentError — When `upper <= lower`.
  @class
  from(_ lower: Int, below upper: Int) -> UniformInt {
    if upper <= lower { ArgumentError.new("UniformInt.from: upper bound must be greater than lower bound").raise() }
    UniformInt(lower, upper)
  }
}

impl Distribution for UniformInt {
  type Output = Int

  /// Draws a uniform integer sample in `[lower, upper)`.
  ///
  /// @typeparam G — Concrete [`Generator`] type.
  /// @param generator — Entropy source.
  /// @returns A random integer within the distribution interval.
  sample<G>(using generator: G) -> Int where G |= Generator {
    generator.nextInt(from: self.lower, below: self.upperExclusive)
  }
}

export UniformInt
