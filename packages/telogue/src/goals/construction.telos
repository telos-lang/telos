//! Argument selection, functor construction, and univ goals.

from ..id import VariableScopeId
from ..scope import ScopedTerm
from ..substitution import Substitution
from ..errors import LogicError
from ..control import (ArgGoal, FunctorGoal, UnivGoal)
from .outcome import GoalOutcome
from ..variable import Variable
from ..term import LogicList
from ..evaluation.term_inspection import TermInspection
from ..evaluation.term_construction import TermConstruction

/// Evaluates this family of built-ins without scheduling the remaining goals.
class ConstructionGoals {
  /// Returns bindings, logical failure, or an evaluation error for this goal.
  @class
  internal evaluate(
    _ goal: Dynamic,
    in substitution: Substitution,
    scope: VariableScopeId
  ) -> GoalOutcome {
    if goal is ArgGoal {
      let branch = substitution.copy
      let indexTerm = branch.dereference(ScopedTerm(value: goal.index, scope: scope))

      if indexTerm.raw.is(Variable) {
        return GoalOutcome::Error(LogicError.instantiation("arg index is unbound"))
      }

      if not (indexTerm.raw is Int) {
        return GoalOutcome::Error(LogicError.typeError("arg index must be an integer"))
      }

      if indexTerm.raw < 1 {
        return GoalOutcome::Error(LogicError.domain("arg index must be positive"))
      }

      let term = branch.dereference(ScopedTerm(value: goal.term, scope: scope))

      if term.raw.is(Variable) {
        return GoalOutcome::Error(LogicError.instantiation("arg term is unbound"))
      }

      match TermInspection.termArgument(term.raw, at: indexTerm.raw - 1) {
        Option::None => {
          return GoalOutcome::Failed
        }
        Option::Some(argument) => {
          if branch.unify(
            ScopedTerm(value: goal.argument, scope: scope),
            with: ScopedTerm(value: argument, scope: term.scope)
          ) {
            return GoalOutcome::Proved(branch)
          }

          return GoalOutcome::Failed
        }
      }
    }

    if goal is FunctorGoal {
      let branch = substitution.copy
      let term = branch.dereference(ScopedTerm(value: goal.term, scope: scope))
      return if term.raw.is(Variable) {
        let functor = branch.dereference(ScopedTerm(value: goal.functor, scope: scope))
        let arity = branch.dereference(ScopedTerm(value: goal.arity, scope: scope))

        if functor.raw.is(Variable) or arity.raw.is(Variable) {
          return GoalOutcome::Error(LogicError.instantiation("functor construction requires functor and arity"))
        }

        match TermConstruction.constructedFunctor(functor.raw, arity.raw) {
          Result::Error(error) => GoalOutcome::Error(error)
          Result::Ok(value) => {
            if branch.unify(
              ScopedTerm(value: goal.term, scope: scope),
              with: ScopedTerm(value: value, scope: scope)
            ) {
              GoalOutcome::Proved(branch)
            } else { GoalOutcome::Failed }
          }
        }
      } else {
        let functor = TermInspection.termFunctor(term.raw)
        let arity = TermInspection.termArity(term.raw)

        if branch.unify(
          ScopedTerm(value: goal.functor, scope: scope),
          with: ScopedTerm(value: functor, scope: term.scope)
        ) and branch.unify(
          ScopedTerm(value: goal.arity, scope: scope),
          with: ScopedTerm(value: arity, scope: term.scope)
        ) {
          GoalOutcome::Proved(branch)
        } else { GoalOutcome::Failed }
      }
    }

    if goal is UnivGoal {
      let branch = substitution.copy
      let term = branch.dereference(ScopedTerm(value: goal.term, scope: scope))
      let components = branch.dereference(ScopedTerm(value: goal.components, scope: scope))
      return if not (term.raw.is(Variable)) {
        if branch.unify(
          ScopedTerm(value: goal.components, scope: scope),
          with: ScopedTerm(value: TermInspection.termComponents(term.raw), scope: term.scope)
        ) {
          GoalOutcome::Proved(branch)
        } else { GoalOutcome::Failed }
      } else {
        if components.raw.is(Variable) {
          return GoalOutcome::Error(LogicError.instantiation("univ requires one instantiated side"))
        }

        if not (components.raw is LogicList) {
          return GoalOutcome::Error(LogicError.typeError("univ components must be a list"))
        }

        match TermInspection.properList(components.raw) {
          Option::None => GoalOutcome::Error(LogicError.typeError("univ components must be a proper list"))
          Option::Some(values) => {
            match TermConstruction.constructedFromComponents(values) {
              Result::Error(error) => GoalOutcome::Error(error)
              Result::Ok(value) => {
                if branch.unify(
                  ScopedTerm(value: goal.term, scope: scope),
                  with: ScopedTerm(value: value, scope: scope)
                ) {
                  GoalOutcome::Proved(branch)
                } else { GoalOutcome::Failed }
              }
            }
          }
        }
      }
    }

    GoalOutcome::Unsupported
  }
}

export ConstructionGoals
