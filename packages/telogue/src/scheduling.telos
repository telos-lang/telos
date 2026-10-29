//! Immutable goal scheduling and control signals exchanged during SLD search.

from .id import VariableScopeId
from .scope import ScopedTerm
from .sequence import LogicSequence

/// A goal paired with its variable scope and owning cut barrier.
data PendingGoal(term: ScopedTerm, barrier: Int)

/// Whether search should try another branch, propagate cut, or stop at a limit.
data SearchSignal {
  /// The branch finished; the caller may try its next alternative.
  Continue

  /// Commit choices until the invocation with this barrier consumes the signal.
  Cut(_ barrier: Int)

  /// The requested number of answers has been collected.
  Stop
}

/// Builds pending goal sequences while preserving source order and ownership.
class Scheduling {
  /// Attaches the owning variable scope and cut barrier to ordered goal values.
  @class
  internal pending(
    _ goals: LogicSequence<Dynamic>,
    scope: VariableScopeId,
    barrier: Int
  ) -> LogicSequence<PendingGoal> {
    let mut result = LogicSequence<PendingGoal>.empty

    // Prepending in reverse order preserves the source's left-to-right order.
    let mut remaining = goals.reversed

    while not remaining.isEmpty {
      result = result.prepending(PendingGoal(
        term: ScopedTerm(value: remaining.first, scope: scope),
        barrier: barrier
      ))
      remaining = remaining.rest
    }
    result
  }

  /// Schedules a clause body before the existing continuation.
  @class
  internal prepend(
    _ prefix: LogicSequence<Dynamic>,
    scope: VariableScopeId,
    barrier: Int,
    before suffix: LogicSequence<PendingGoal>
  ) -> LogicSequence<PendingGoal> {
    self.pending(prefix, scope: scope, barrier: barrier).followedBy(suffix)
  }
}

export (PendingGoal, SearchSignal, Scheduling)
