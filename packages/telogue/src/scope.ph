//! Scoped term and variable identities used by unification and answers.
//! Display names never replace declaration and invocation identity.

from .id import (VariableId, VariableScopeId)

/// A variable identity qualified by the query or rule invocation that owns it.
data ScopedVariable(
  identity: VariableId,
  scope: VariableScopeId,
  name: Symbol,
)

impl ScopedVariable {
  /// Compares logical identity rather than the display label.
  ==(_ other: Dynamic) -> Bool {
    if other is ScopedVariable {
      return identity == other.identity and scope == other.scope
    }
    false
  }

  /// Hashes the identity used by equality.
  hash -> Int { identity.hash ^ scope.hash }

  /// Renders the value for diagnostics and examples.
  toString -> String { "\(name)#\(scope)" }
}

/// An unbound variable preserved in a reified answer.
data AnswerVariable private(key: ScopedVariable)

impl AnswerVariable {
  /// Wraps engine-owned state for an answer value.
  @class
  internal from(_ key: ScopedVariable) -> Self { AnswerVariable(key: key) }

  /// Returns the original variable label.
  name -> Symbol { key.name }

  /// Compares logical identity rather than the display label.
  ==(_ other: Dynamic) -> Bool {
    if other is AnswerVariable {
      return key == other.key
    }
    false
  }

  /// Hashes the identity used by equality.
  hash -> Int { key.hash }

  /// Renders the value for diagnostics and examples.
  toString -> String { "_\(key.name)" }
}

/// A term together with the variable namespace in which it must be read.
data ScopedTerm(value: Dynamic, scope: VariableScopeId)

impl ScopedTerm {
  /// Returns the term value without its scope wrapper.
  raw -> Dynamic { value }
}

export (ScopedVariable, AnswerVariable, ScopedTerm)
