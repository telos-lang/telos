//! Probability distribution sampling protocol.
//!
//! Defines the [`Distribution`] trait for generating typed random variates
//! from an arbitrary [`Generator`].

from .generator import Generator

/// Sampling protocol for probability distributions.
///
/// Implemented by distribution types that produce random variates of type
/// `Output` using an underlying deterministic or non-deterministic [`Generator`].
trait Distribution {
  /// Resulting sample type produced by this distribution.
  type Output

  /// Draws a random sample from this distribution using the given `generator`.
  ///
  /// @typeparam G — Concrete [`Generator`] type.
  /// @param generator — Random generator used for entropy.
  /// @returns A sampled value of type [`Distribution::Output`].
  sample<G>(using generator: G) -> Self::Output where G |= Generator
}

export Distribution
