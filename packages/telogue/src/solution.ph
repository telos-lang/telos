//! One proof and its query-scoped answer bindings.

from .id import VariableScopeId
from .variable import Variable
from .substitution import Substitution

/// One successful proof with answers deeply reified on demand.
data Solution private(
  substitution: Substitution,
  queryScope: VariableScopeId,
)

impl Solution {
  /// Wraps engine-owned state for an answer value.
  @class
  internal from(_ substitution: Substitution, scope: VariableScopeId) -> Self {
    Solution(substitution: substitution.copy, queryScope: scope)
  }

  /// Forks the answer cursor for resuming a nested proof.
  internal state -> Substitution { substitution.copy }

  /// Returns the deeply reified answer for the supplied query variable.
  value<T>(of variable: Variable<T>) -> Object {
    substitution.resolve(variable, in: queryScope)
  }
}

export Solution
