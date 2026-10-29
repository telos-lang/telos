//! Strict term identity without binding variables or conflating numeric kinds.

from ..scope import (ScopedVariable, ScopedTerm)
from ..substitution import Substitution
from ..variable import Variable
from ..predicate import Relationship
from ..term import (Structure, ResolvedStructure, LogicList)

/// Compares dereferenced terms by strict, scope-aware identity.
class TermIdentity {
  /// Tests strict identity with scoped variables and distinct numeric kinds.
  @class
  internal termIdentical(
    _ leftInput: ScopedTerm,
    _ rightInput: ScopedTerm,
    substitution: Substitution
  ) -> Bool {
    let left = substitution.dereference(leftInput)
    let right = substitution.dereference(rightInput)

    if left.raw.is(Variable) or right.raw.is(Variable) {
      if not (left.raw.is(Variable) and right.raw.is(Variable)) {
        return false
      }

      return ScopedVariable(
        identity: left.raw.identity,
        scope: left.scope,
        name: left.raw.symbol
      ) == ScopedVariable(
        identity: right.raw.identity,
        scope: right.scope,
        name: right.raw.symbol
      )
    }

    if left.raw is Int or left.raw is Float or right.raw is Int or right.raw is Float {
      // Strict identity keeps numeric kinds distinct; NaN is never identical.

      if left.raw is Int and right.raw is Int {
        return left.raw == right.raw
      }

      if left.raw is Float and right.raw is Float {
        return not left.raw.isNaN and not right.raw.isNaN and left.raw == right.raw
      }

      return false
    }

    if left.raw.is(Relationship) or right.raw.is(Relationship) {
      if not (left.raw.is(Relationship) and right.raw.is(Relationship)) {
        return false
      }

      if left.raw.predicateIdentity != right.raw.predicateIdentity or left.raw.arity != right.raw.arity {
        return false
      }

      let mut index = 0

      while index < left.raw.arity {
        if not self.termIdentical(
          ScopedTerm(value: left.raw.argument(at: index), scope: left.scope),
          ScopedTerm(value: right.raw.argument(at: index), scope: right.scope),
          substitution
        ) {
          return false
        }
        index = index + 1
      }

      return true
    }

    if left.raw is Structure or right.raw is Structure {
      if not (left.raw is Structure and right.raw is Structure) {
        return false
      }

      if left.raw.functor != right.raw.functor or left.raw.arity != right.raw.arity {
        return false
      }

      let mut index = 0

      while index < left.raw.arity {
        if not self.termIdentical(
          ScopedTerm(value: left.raw.argument(at: index), scope: left.scope),
          ScopedTerm(value: right.raw.argument(at: index), scope: right.scope),
          substitution
        ) {
          return false
        }
        index = index + 1
      }

      return true
    }

    if left.raw is ResolvedStructure or right.raw is ResolvedStructure {
      if not (left.raw is ResolvedStructure and right.raw is ResolvedStructure) {
        return false
      }

      if left.raw.functor != right.raw.functor or left.raw.arity != right.raw.arity {
        return false
      }

      let mut index = 0

      while index < left.raw.arity {
        if not self.termIdentical(
          ScopedTerm(value: left.raw.argument(at: index), scope: left.scope),
          ScopedTerm(value: right.raw.argument(at: index), scope: right.scope),
          substitution
        ) {
          return false
        }
        index = index + 1
      }

      return true
    }

    if left.raw is LogicList or right.raw is LogicList {
      if not (left.raw is LogicList and right.raw is LogicList) {
        return false
      }

      let leftList: LogicList = left.raw
      let rightList: LogicList = right.raw

      if leftList.isNil or rightList.isNil {
        return leftList.isNil and rightList.isNil
      }

      return self.termIdentical(
        ScopedTerm(value: leftList.head, scope: left.scope),
        ScopedTerm(value: rightList.head, scope: right.scope),
        substitution
      ) and self.termIdentical(
        ScopedTerm(value: leftList.tail, scope: left.scope),
        ScopedTerm(value: rightList.tail, scope: right.scope),
        substitution
      )
    }
    left.raw == right.raw
  }
}

export TermIdentity
