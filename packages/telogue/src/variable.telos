//! Typed logic variables with fresh identity and a human-readable label.

from .id import VariableId

/// A typed logic variable; its label is separate from its identity.
data Variable<T> private(
  id: VariableId,
  name: Symbol,
)

impl<T> Variable<T> {
  /// Creates a fresh variable identity with the supplied display label.
  @class
  named(name: Symbol) -> Self {
    Variable<T>(
      id: VariableId.fresh,
      name: name
    )
  }

  /// Creates a fresh variable labeled _; separate calls never share identity.
  @class
  anonymous -> Self { self.named(Symbol.intern("_")) }

  /// Returns the identity used with an invocation scope during resolution.
  identity -> VariableId { id }

  /// Returns the variable's display label.
  symbol -> Symbol { name }

  /// Compares logical identity rather than the display label.
  ==(_ other: Dynamic) -> Bool {
    if other.is(Variable) {
      return id == other.identity
    }
    false
  }

  /// Hashes the identity used by equality.
  hash -> Int { id.hash }

  /// Renders the value for diagnostics and examples.
  toString -> String { "\(name)" }
}

export Variable
