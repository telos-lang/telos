//! The predicate-call interface consumed by the resolver.
//! Typed relationships expose identity and positional arguments through this trait.

from .id import PredicateId

/// Exposes the predicate identity and arguments of a relationship call.
trait Goal {
  /// Returns the canonical identity used to match predicate calls.
  predicateId -> PredicateId

  /// Returns the display name; it does not determine predicate identity.
  predicateName -> Symbol

  /// Returns the number of positional arguments.
  arity -> Int

  /// Reads a zero-based argument for unification.
  argument(at index: Int) -> Dynamic
}

export Goal
