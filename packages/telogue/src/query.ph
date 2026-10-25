//! Immutable, ordered conjunctions with a fresh query-variable scope.

from .id import VariableScopeId
from .sequence import LogicSequence

/// An immutable conjunction. Reusing a Variable shares its identity;
/// its name is only a label. Goals run in the order supplied to Query.of.
data Query<*Goals> private(
  goals: LogicSequence<Dynamic>,
  scope: VariableScopeId,
)

impl<*Goals> Query<*Goals> {
  /// Captures goals in order and allocates their query scope.
  @class
  of(*goals: Pack<*Goals>) -> Self {
    Query<*Goals>(
      goals: LogicSequence<Dynamic>.fromView(goals.positionalView),
      scope: VariableScopeId.fresh
    )
  }

  /// Returns the number of goals in the conjunction.
  size -> Int { goals.size }

  /// Reports whether the conjunction has no goals; an empty query succeeds once.
  isEmpty -> Bool { goals.isEmpty }

  /// Reads a zero-based goal from the conjunction.
  goal(at index: Int) -> Dynamic { goals.at(index) }

  /// Returns a fresh list; changing it cannot change the query.
  goalList -> List<Dynamic> { goals.toList }

  /// Shares immutable goal storage with the resolver and control constructors.
  internal goalSequence -> LogicSequence<Dynamic> { goals }

  /// Returns the scope qualifying variables during this query's execution.
  variableScope -> VariableScopeId { scope }
}

export Query
