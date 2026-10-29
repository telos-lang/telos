//! Term copying and variable enumeration goals.

from ..id import VariableScopeId
from ..scope import (ScopedTerm, ScopedVariable)
from ..substitution import Substitution
from ..control import (CopyTermGoal, TermVariablesGoal)
from .outcome import GoalOutcome
from ..variable import Variable
from ..term import LogicList
from ..evaluation.term_copy import TermCopy

/// Evaluates this family of built-ins without scheduling the remaining goals.
class CopyGoals {
  /// Returns bindings, logical failure, or an evaluation error for this goal.
  @class
  internal evaluate(
    _ goal: Dynamic,
    in substitution: Substitution,
    scope: VariableScopeId
  ) -> GoalOutcome {
    if goal is CopyTermGoal {
      let branch = substitution.copy
      let mappings: Map<ScopedVariable, Variable<Dynamic>> = Map<ScopedVariable, Variable<Dynamic>>.new()
      let copied = TermCopy.copyTerm(goal.term, in: scope, substitution: branch, mappings: mappings)

      if branch.unify(
        ScopedTerm(value: goal.copy, scope: scope),
        with: ScopedTerm(value: copied, scope: scope)
      ) {
        return GoalOutcome::Proved(branch)
      }

      return GoalOutcome::Failed
    }

    if goal is TermVariablesGoal {
      let branch = substitution.copy
      let variables = List<Dynamic>.new()
      TermCopy.appendTermVariables(
        goal.term,
        in: scope,
        substitution: branch,
        into: variables,
        seen: Set<ScopedVariable>.new()
      )

      if branch.unify(
        ScopedTerm(value: goal.variables, scope: scope),
        with: ScopedTerm(value: LogicList.from(variables), scope: scope)
      ) {
        return GoalOutcome::Proved(branch)
      }

      return GoalOutcome::Failed
    }

    GoalOutcome::Unsupported
  }
}

export CopyGoals
