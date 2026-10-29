//! Step, recursion-depth, and answer budgets for one search.

from .errors import LogicError

/// Step, depth, and solution budgets; zero disables the corresponding limit.
data SearchLimits(
  /// Maximum charged search calls; zero disables this budget.
  maxSteps: Int,
  /// Maximum recursive search depth; zero disables this budget.
  maxDepth: Int,
  /// Maximum collected answers; zero enumerates without an answer limit.
  maxSolutions: Int,
)

impl SearchLimits {
  /// Disables step, depth, and solution budgets.
  @class
  unbounded -> Self { SearchLimits(maxSteps: 0, maxDepth: 0, maxSolutions: 0) }

  /// Sets the three budgets; zero disables an individual limit.
  @class
  new(maxSteps: Int, maxDepth: Int, maxSolutions: Int) -> Self {
    SearchLimits(
      maxSteps: maxSteps,
      maxDepth: maxDepth,
      maxSolutions: maxSolutions
    )
  }
  /// Checks a scheduler-owned step count and depth without changing either.
  internal check(steps: Int, depth: Int) -> Result<Unit, LogicError> {
    if maxSteps > 0 and steps > maxSteps {
      return Result<Unit, LogicError>::Error(
        LogicError.resource("Telogue search step limit exceeded")
      )
    }

    if maxDepth > 0 and depth > maxDepth {
      return Result<Unit, LogicError>::Error(
        LogicError.resource("Telogue search depth limit exceeded")
      )
    }

    Result<Unit, LogicError>::Ok(())
  }
}

export SearchLimits
