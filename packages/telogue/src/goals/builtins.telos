//! Built-in dispatch from one scoped goal to a branch outcome.

from ..id import VariableScopeId
from ..substitution import Substitution
from ..control import (
  ArithmeticIsGoal, NumericComparisonGoal,
  TermComparisonGoal, CompareTermsGoal, TermPredicateGoal,
  ArgGoal, FunctorGoal, UnivGoal,
  CopyTermGoal, TermVariablesGoal,
)
from .outcome import GoalOutcome
from .arithmetic import ArithmeticGoals
from .comparison import ComparisonGoals
from .construction import ConstructionGoals
from .copy import CopyGoals

/// Dispatches stateless built-ins without owning search counters or alternatives.
class Builtins {
  /// Evaluates a recognized built-in or leaves the goal to the search scheduler.
  @class
  internal evaluate(
    _ goal: Dynamic,
    in substitution: Substitution,
    scope: VariableScopeId
  ) -> GoalOutcome {
    if goal is ArithmeticIsGoal or goal is NumericComparisonGoal {
      return ArithmeticGoals.evaluate(goal, in: substitution, scope: scope)
    }

    if goal is TermComparisonGoal or goal is CompareTermsGoal or goal is TermPredicateGoal {
      return ComparisonGoals.evaluate(goal, in: substitution, scope: scope)
    }

    if goal is ArgGoal or goal is FunctorGoal or goal is UnivGoal {
      return ConstructionGoals.evaluate(goal, in: substitution, scope: scope)
    }

    if goal is CopyTermGoal or goal is TermVariablesGoal {
      return CopyGoals.evaluate(goal, in: substitution, scope: scope)
    }

    GoalOutcome::Unsupported
  }
}

export Builtins
