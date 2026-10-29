//! Bernoulli trial probability distribution.
//!
//! Defines [`Bernoulli`] for sampling boolean outcomes with success probability `p`.

from .generator import Generator
from .distribution import Distribution

/// Probability distribution producing boolean outcomes with success probability `p`.
data Bernoulli private(_ probability: Float)

impl Bernoulli {
  /// Creates a Bernoulli distribution with success probability `probability`.
  ///
  /// @param probability — Value in the inclusive range `[0.0, 1.0]`.
  /// @returns A [`Bernoulli`] distribution.
  /// @raises ArgumentError — When `probability` is NaN or outside `[0.0, 1.0]`.
  @class
  new(_ probability: Float) -> Bernoulli {
    if probability.isNaN or probability < 0.0 or probability > 1.0 {
      ArgumentError.new("Bernoulli.new: probability must be in 0.0..=1.0").raise()
    }
    Bernoulli(probability)
  }

  /// Expected value (mean) of the boolean indicator (`false = 0`, `true = 1`).
  mean -> Float { self.probability }

  /// Variance of the boolean indicator (`false = 0`, `true = 1`).
  variance -> Float { self.probability * (1.0 - self.probability) }
}

impl Distribution for Bernoulli {
  type Output = Bool

  /// Draws a boolean sample according to this distribution's success probability.
  ///
  /// @typeparam G — Concrete [`Generator`] type.
  /// @param generator — Entropy source.
  /// @returns `true` with probability `p`, `false` otherwise.
  sample<G>(using generator: G) -> Bool where G |= Generator {
    if self.probability == 0.0 { return false }
    if self.probability == 1.0 { return true }
    generator.nextFloat < self.probability
  }
}

export Bernoulli
