//! Term-order, strict-identity, kind, and groundness goals.

from ..id import VariableScopeId
from ..scope import ScopedTerm
from ..substitution import Substitution
from ..control import (TermComparisonGoal, CompareTermsGoal, TermPredicateGoal)
from .outcome import GoalOutcome
from ..variable import Variable
from ..predicate import Relationship
from ..term import (Structure, ResolvedStructure, LogicList)
from ..term_order import TermOrder
from ..evaluation.term_identity import TermIdentity
from ..evaluation.term_inspection import TermInspection

/// Evaluates this family of built-ins without scheduling the remaining goals.
class ComparisonGoals {
  /// Returns bindings, logical failure, or an evaluation error for this goal.
  @class
  internal evaluate(
    _ goal: Dynamic,
    in substitution: Substitution,
    scope: VariableScopeId
  ) -> GoalOutcome {
    if goal is TermComparisonGoal {
      let left = substitution.dereference(ScopedTerm(value: goal.left, scope: scope))
      let right = substitution.dereference(ScopedTerm(value: goal.right, scope: scope))
      let accepted = if goal.operator == #equal {
        TermIdentity.termIdentical(left, right, substitution)
      } else if goal.operator == #notEqual {
        not TermIdentity.termIdentical(left, right, substitution)
      } else {
        TermInspection.termRelation(
          goal.operator,
          TermOrder.compare(left.raw, right.raw, left.scope, right.scope)
        )
      }

      if accepted {
        return GoalOutcome::Proved(substitution)
      }

      return GoalOutcome::Failed
    }

    if goal is CompareTermsGoal {
      let left = substitution.dereference(ScopedTerm(value: goal.left, scope: scope))
      let right = substitution.dereference(ScopedTerm(value: goal.right, scope: scope))
      let order = TermOrder.compare(left.raw, right.raw, left.scope, right.scope)
      let branch = substitution.copy

      if branch.unify(
        ScopedTerm(value: goal.order, scope: scope),
        with: ScopedTerm(value: TermInspection.orderSymbol(order), scope: scope)
      ) {
        return GoalOutcome::Proved(branch)
      }

      return GoalOutcome::Failed
    }

    if goal is TermPredicateGoal {
      let term = substitution.dereference(ScopedTerm(value: goal.term, scope: scope))
      let isVariable = term.raw.is(Variable)
      let isAtom = term.raw is Symbol or (term.raw is LogicList and term.raw == LogicList::Nil)
      let isNumber = term.raw is Int or term.raw is Float
      let isCompound = term.raw.is(Relationship) or term.raw is Structure or term.raw is ResolvedStructure or
        (term.raw is LogicList and term.raw != LogicList::Nil)
      let accepted = if goal.kind == #var { isVariable } else if goal.kind == #nonvar {
        not isVariable
      } else if goal.kind == #atom {
        isAtom
      } else if goal.kind == #number {
        isNumber
      } else if goal.kind == #compound {
        isCompound
      } else {
        TermInspection.isGround(term.raw, in: substitution, scope: term.scope)
      }

      if accepted {
        return GoalOutcome::Proved(substitution)
      }

      return GoalOutcome::Failed
    }

    GoalOutcome::Unsupported
  }
}

export ComparisonGoals
