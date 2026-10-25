//! Single-goal outcomes interpreted by the search scheduler.

from ..substitution import Substitution
from ..errors import LogicError

/// A built-in either rejects a branch, supplies bindings, reports an error,
/// or leaves the goal for the control/clause resolver.
data GoalOutcome {
  /// This handler does not recognize the goal.
  Unsupported

  /// The goal has no proof under the supplied bindings.
  Failed

  /// Continue the conjunction using these branch-local bindings.
  Proved(_ substitution: Substitution)

  /// Forward an evaluation error to the query caller.
  Error(_ error: LogicError)
}

export GoalOutcome
