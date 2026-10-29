//! Groundness, compound inspection, list decomposition, and order predicates.

from ..id import VariableScopeId
from ..scope import ScopedTerm
from ..substitution import Substitution
from ..variable import Variable
from ..predicate import Relationship
from ..term import (Structure, ResolvedStructure, LogicList)

/// Reads term structure and tests properties without changing bindings.
class TermInspection {
  /// Recursively checks that no unbound variable remains in the term.
  @class
  internal isGround(
    _ value: Dynamic,
    in substitution: Substitution,
    scope: VariableScopeId
  ) -> Bool {
    let term = substitution.dereference(ScopedTerm(value: value, scope: scope))

    if term.raw.is(Variable) {
      return false
    }

    if term.raw.is(Relationship) or term.raw is Structure or term.raw is ResolvedStructure {
      let mut index = 0

      while index < term.raw.arity {
        if not self.isGround(
          term.raw.argument(at: index),
          in: substitution,
          scope: term.scope
        ) {
          return false
        }
        index = index + 1
      }
    }

    if term.raw is LogicList {
      let list: LogicList = term.raw

      if list.isNil {
        return true
      }

      return self.isGround(list.head, in: substitution, scope: term.scope) and
        self.isGround(list.tail, in: substitution, scope: term.scope)
    }
    true
  }

  /// Reads a zero-based compound argument; list cells expose head and tail.
  @class
  internal termArgument(_ value: Dynamic, at index: Int) -> Option<Dynamic> {
    if value.is(Relationship) or value is Structure or value is ResolvedStructure {
      if index < 0 or index >= value.arity {
        return Option<Dynamic>::None
      }

      return Option<Dynamic>::Some(value.argument(at: index))
    }

    if value is LogicList {
      let list: LogicList = value

      if list.isNil {
        return Option<Dynamic>::None
      }

      if index == 0 {
        return Option<Dynamic>::Some(list.head)
      }

      if index == 1 {
        return Option<Dynamic>::Some(list.tail)
      }

      return Option<Dynamic>::None
    }
    Option<Dynamic>::None
  }

  /// Reads the symbolic functor, list-cell name, or atomic value.
  @class
  internal termFunctor(_ value: Dynamic) -> Dynamic {
    if value.is(Relationship) {
      return value.predicateName
    }

    if value.is(Structure) {
      return value.functor
    }

    if value.is(ResolvedStructure) {
      return value.functor
    }

    if value is Symbol or value is Int or value is Float {
      return value
    }

    if value is LogicList {
      return if value.isNil { Symbol.intern("[]") } else { Symbol.intern(".") }
    }
    Symbol.intern(value.toString)
  }

  /// Returns the compound arity, treating a nonempty list cell as arity two.
  @class
  internal termArity(_ value: Dynamic) -> Int {
    if value.is(Relationship) or value is Structure or value is ResolvedStructure {
      return value.arity
    }

    if value is LogicList {
      let list: LogicList = value
      return if list.isNil { 0 } else { 2 }
    }
    0
  }

  /// Collects a closed logic list, rejecting open or improper tails.
  @class
  internal properList(_ value: Dynamic) -> Option<List<Dynamic>> {
    let result = List<Dynamic>.new()
    let mut current = value

    while current is LogicList {
      let list: LogicList = current

      if list.isNil {
        return Option<List<Dynamic>>::Some(result)
      }
      result.append(list.head)
      current = list.tail
    }
    Option<List<Dynamic>>::None
  }

  /// Interprets a comparison operator against a standard-order result.
  @class
  internal termRelation(_ operator: Symbol, _ order: Ordering) -> Bool {
    if operator == #equal {
      return order == Ordering::Equal
    }

    if operator == #notEqual {
      return order != Ordering::Equal
    }

    if operator == #less {
      return order == Ordering::Less
    }

    if operator == #lessEqual {
      return order == Ordering::Less or order == Ordering::Equal
    }

    if operator == #greater {
      return order == Ordering::Greater
    }
    order == Ordering::Greater or order == Ordering::Equal
  }

  /// Converts an ordering result into the symbol returned by compare/3.
  @class
  internal orderSymbol(_ order: Ordering) -> Symbol {
    if order == Ordering::Less {
      return #less
    }

    if order == Ordering::Greater {
      return #greater
    }
    #equal
  }

  /// Decomposes a term into a logic list of functor followed by arguments.
  @class
  internal termComponents(_ value: Dynamic) -> LogicList {
    let values = List<Dynamic>.new()
    values.append(self.termFunctor(value))
    let mut index = 0

    while index < self.termArity(value) {
      values.append(self.termArgument(value, at: index).unwrap)
      index = index + 1
    }
    LogicList.from(values)
  }
}

export TermInspection
