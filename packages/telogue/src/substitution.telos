//! Persistent branch bindings, occurs-checked unification, and deep reification.
//! Only branch cursors mutate; their immutable histories remain shareable.

from .id import VariableScopeId
from .variable import Variable
from .scope import (ScopedVariable, AnswerVariable, ScopedTerm)
from .term import (Structure, LogicList, ResolvedStructure)
from .predicate import Relationship

/// An immutable binding spine shared by sibling branches.
data BindingChain {
  /// No bindings have been made in this history.
  Empty

  /// One binding and the immutable history that preceded it.
  Bound(_ variable: ScopedVariable, _ term: ScopedTerm, _ rest: BindingChain)
}

/// A branch cursor over persistent bindings. Forking shares the spine;
/// binding adds a node, and failed unification restores the original cursor.
class Substitution {
  /// Only the cursor changes; all nodes it points to remain immutable.
  mut _bindings: BindingChain

  /// Creates a substitution with no bindings.
  @constructor
  new() {
    _bindings = BindingChain::Empty
  }

  /// Creates a branch cursor sharing the supplied immutable binding history.
  @constructor
  private newWith(_ values: BindingChain) {
    _bindings = values
  }

  /// Forks a cursor without copying or changing the immutable binding history.
  copy -> Substitution { Substitution.newWith(_bindings) }

  /// Finds the newest binding for the scoped variable.
  private binding(for variable: ScopedVariable) -> Option<ScopedTerm> {
    // New bindings are at the front; the first match is the current value.
    let mut remaining = _bindings

    while true {
      match remaining {
        BindingChain::Empty => {
          return Option<ScopedTerm>::None
        }
        BindingChain::Bound(key, term, rest) => {
          if key == variable {
            return Option<ScopedTerm>::Some(term)
          }
          remaining = rest
        }
      }
    }
    Option<ScopedTerm>::None
  }

  /// Qualifies a variable identity with its invocation scope.
  private key(for term: ScopedTerm) -> ScopedVariable {
    ScopedVariable(
      identity: term.raw.identity,
      scope: term.scope,
      name: term.raw.symbol
    )
  }

  /// Follows variable aliases until reaching an unbound variable or a concrete term.
  dereference(_ original: ScopedTerm) -> ScopedTerm {
    let mut current = original
    let seen = Set<ScopedVariable>.new()

    // Follow aliases without changing the persistent binding history.

    while current.raw.is(Variable) {
      let variable = self.key(for: current)

      if seen.contains(variable) {
        return current
      }
      seen.add(variable)

      match self.binding(for: variable) {
        Option::Some(term) => { current = term }
        Option::None => {
          return current
        }
      }
    }
    current
  }

  /// Detects whether binding the variable to the candidate would create a cycle.
  private occurs(_ variable: ScopedVariable, in candidate: ScopedTerm) -> Bool {
    let term = self.dereference(candidate)

    // Compare scoped identities, then descend into compound arguments or tails.

    if term.raw.is(Variable) {
      return variable == self.key(for: term)
    }

    if term.raw.is(Relationship) {
      let mut index = 0

      while index < term.raw.arity {
        if self.occurs(variable, in: ScopedTerm(
          value: term.raw.argument(at: index),
          scope: term.scope
        )) {
          return true
        }
        index = index + 1
      }
    }

    if term.raw is Structure {
      let mut index = 0

      while index < term.raw.arity {
        if self.occurs(variable, in: ScopedTerm(
          value: term.raw.argument(at: index),
          scope: term.scope
        )) {
          return true
        }
        index = index + 1
      }
    }

    if term.raw is LogicList {
      let list: LogicList = term.raw

      if list.isNil {
        return false
      }

      return self.occurs(variable, in: ScopedTerm(value: list.head, scope: term.scope)) or
        self.occurs(variable, in: ScopedTerm(value: list.tail, scope: term.scope))
    }
    false
  }

  /// Adds one binding after rejecting cyclic terms.
  private bind(_ variableTerm: ScopedTerm, to valueTerm: ScopedTerm) -> Bool {
    let variable = self.key(for: variableTerm)

    if self.occurs(variable, in: valueTerm) {
      return false
    }
    _bindings = BindingChain::Bound(variable, valueTerm, _bindings)
    true
  }

  /// Unifies matching predicate identities and their ordered arguments.
  private unifyRelationships(_ left: ScopedTerm, _ right: ScopedTerm) -> Bool {
    if left.raw.predicateId != right.raw.predicateId or
      left.raw.arity != right.raw.arity {
        return false
      }
    let mut index = 0

    while index < left.raw.arity {
      if not self.unify(
        ScopedTerm(value: left.raw.argument(at: index), scope: left.scope),
        with: ScopedTerm(value: right.raw.argument(at: index), scope: right.scope)
      ) {
        return false
      }
      index = index + 1
    }
    true
  }

  /// Unifies symbolic compounds with the same functor and arity.
  private unifyStructures(_ left: ScopedTerm, _ right: ScopedTerm) -> Bool {
    if left.raw.functor != right.raw.functor or
      left.raw.arity != right.raw.arity {
        return false
      }
    let mut index = 0

    while index < left.raw.arity {
      if not self.unify(
        ScopedTerm(value: left.raw.argument(at: index), scope: left.scope),
        with: ScopedTerm(value: right.raw.argument(at: index), scope: right.scope)
      ) {
        return false
      }
      index = index + 1
    }
    true
  }

  /// Unifies corresponding list heads and tails, including open tails.
  private unifyLists(_ left: ScopedTerm, _ right: ScopedTerm) -> Bool {
    let leftList: LogicList = left.raw
    let rightList: LogicList = right.raw

    if leftList.isNil or rightList.isNil {
      return leftList.isNil and rightList.isNil
    }
    self.unify(
      ScopedTerm(value: leftList.head, scope: left.scope),
      with: ScopedTerm(value: rightList.head, scope: right.scope)
    ) and self.unify(
      ScopedTerm(value: leftList.tail, scope: left.scope),
      with: ScopedTerm(value: rightList.tail, scope: right.scope)
    )
  }

  /// Robinson unification with dereferencing, variable aliasing, an occurs
  /// check, and recursive compound/list unification.
  unify(_ leftInput: ScopedTerm, with rightInput: ScopedTerm) -> Bool {
    let original = _bindings

    // A later argument may fail after earlier arguments have already bound.
    // Restoring this one pointer rolls back the whole compound attempt.

    if self.unifyTerms(leftInput, with: rightInput) {
      return true
    }
    _bindings = original
    false
  }

  /// Dispatches dereferenced terms to variable, compound, list, or atomic unification.
  private unifyTerms(_ leftInput: ScopedTerm, with rightInput: ScopedTerm) -> Bool {
    let left = self.dereference(leftInput)
    let right = self.dereference(rightInput)

    if left.raw.is(Variable) and right.raw.is(Variable) {
      let leftKey = self.key(for: left)
      let rightKey = self.key(for: right)

      if leftKey == rightKey {
        return true
      }

      return self.bind(left, to: right)
    }

    if left.raw.is(Variable) {
      return self.bind(left, to: right)
    }

    if right.raw.is(Variable) {
      return self.bind(right, to: left)
    }

    if left.raw.is(Relationship) and right.raw.is(Relationship) {
      return self.unifyRelationships(left, right)
    }

    if left.raw is Structure and right.raw is Structure {
      return self.unifyStructures(left, right)
    }

    if left.raw is LogicList and right.raw is LogicList {
      return self.unifyLists(left, right)
    }
    left.raw == right.raw
  }

  /// Recursively resolves a term into an answer detached from the mutable branch cursor.
  reify(_ original: ScopedTerm) -> Object {
    let term = self.dereference(original)

    // Retain the identity of an unresolved variable without exposing the cursor.

    if term.raw.is(Variable) {
      let answer: Dynamic = AnswerVariable.from(self.key(for: term))
      return answer
    }

    if term.raw.is(Relationship) {
      let arguments = List<Dynamic>.withCapacity(term.raw.arity)
      let mut index = 0

      while index < term.raw.arity {
        arguments.append(self.reify(ScopedTerm(
          value: term.raw.argument(at: index),
          scope: term.scope
        )))
        index = index + 1
      }

      let resolved: Dynamic = ResolvedStructure.fromList(term.raw.predicateName, arguments)
      return resolved
    }

    if term.raw is Structure {
      let arguments = List<Dynamic>.withCapacity(term.raw.arity)
      let mut index = 0

      while index < term.raw.arity {
        arguments.append(self.reify(ScopedTerm(
          value: term.raw.argument(at: index),
          scope: term.scope
        )))
        index = index + 1
      }

      let resolved: Dynamic = ResolvedStructure.fromList(term.raw.functor, arguments)
      return resolved
    }

    if term.raw is LogicList {
      let list: LogicList = term.raw

      if list.isNil {
        let resolved: Dynamic = LogicList::Nil
        return resolved
      }

      let resolved: Dynamic = LogicList::Cons(
        self.reify(ScopedTerm(value: list.head, scope: term.scope)),
        self.reify(ScopedTerm(value: list.tail, scope: term.scope))
      )
      return resolved
    }

    let resolved: Dynamic = term.raw
    return resolved
  }

  /// Reifies a query variable in its owning scope.
  resolve<T>(_ variable: Variable<T>, in scope: VariableScopeId) -> Object {
    return self.reify(ScopedTerm(value: variable, scope: scope))
  }
}

export Substitution
