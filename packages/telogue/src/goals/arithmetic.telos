//! Arithmetic evaluation and numeric comparison goals.

from ..id import VariableScopeId
from ..scope import ScopedTerm
from ..substitution import Substitution
from ..control import (ArithmeticIsGoal, NumericComparisonGoal)
from .outcome import GoalOutcome
from ..evaluation.arithmetic import ArithmeticEvaluator
from ..evaluation.numeric_operations import NumericOperations

/// Evaluates this family of built-ins without scheduling the remaining goals.
class ArithmeticGoals {
  /// Returns bindings, logical failure, or an evaluation error for this goal.
  @class
  internal evaluate(
    _ goal: Dynamic,
    in substitution: Substitution,
    scope: VariableScopeId
  ) -> GoalOutcome {
    if goal is ArithmeticIsGoal {
      match ArithmeticEvaluator.evaluate(goal.expression, in: substitution, scope: scope) {
        Result::Error(error) => {
          return GoalOutcome::Error(error)
        }
        Result::Ok(value) => {
          let branch = substitution.copy

          if branch.unify(
            ScopedTerm(value: goal.target, scope: scope),
            with: ScopedTerm(value: value, scope: scope)
          ) {
            return GoalOutcome::Proved(branch)
          }

          return GoalOutcome::Failed
        }
      }
    }

    if goal is NumericComparisonGoal {
      match ArithmeticEvaluator.evaluate(goal.left, in: substitution, scope: scope) {
        Result::Error(error) => {
          return GoalOutcome::Error(error)
        }
        Result::Ok(leftValue) => {
          match ArithmeticEvaluator.evaluate(goal.right, in: substitution, scope: scope) {
            Result::Error(error) => {
              return GoalOutcome::Error(error)
            }
            Result::Ok(rightValue) => {
              if NumericOperations.numericRelation(goal.operator, leftValue, rightValue) {
                return GoalOutcome::Proved(substitution)
              }

              return GoalOutcome::Failed
            }
          }
        }
      }
    }

    GoalOutcome::Unsupported
  }
}

export ArithmeticGoals
