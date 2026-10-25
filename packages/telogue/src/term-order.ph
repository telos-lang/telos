//! Standard term ordering for Telogue comparison goals.
//! Ordering is distinct from unification and strict term identity.

from .id import VariableScopeId
from .variable import Variable
from .term import (Structure, LogicList, ResolvedStructure)
from .relationship import Relationship

/// The one standard-order authority used by Telogue comparisons. The scope
/// arguments matter only for unbound variables; all other terms are compared
/// structurally and lexicographically.
class TermOrder {
  /// Ranks variables before numbers, atoms, and compounds.
  @class
  private category(_ value: Dynamic) -> Int {
    if value is Variable {
      return 0
    }

    if value is Int or value is Float {
      return 1
    }

    if value is Symbol {
      return 2
    }

    if value is LogicList {
      return if value.isNil { 2 } else { 3 }
    }

    if value is Structure or value is ResolvedStructure or value is Relationship {
      return 3
    }

    // Telos data singletons are treated as atom-like values for the typed API.
    2
  }

  /// Returns the textual key used to order atom-like values.
  @class
  private atomText(_ value: Dynamic) -> String {
    if value is LogicList {
      return if value.isNil { "[]" } else { "." }
    }
    value.toString
  }

  /// Recognizes a floating-point NaN without coercing other values.
  @class
  private isNaN(_ value: Dynamic) -> Bool {
    value is Float and value.isNaN
  }

  /// Orders numeric values, placing NaNs after other numbers.
  @class
  private compareNumbers(_ left: Dynamic, _ right: Dynamic) -> Ordering {
    // NaNs share an ordering position, even though strict identity rejects them.
    let leftNaN = self.isNaN(left)
    let rightNaN = self.isNaN(right)

    if leftNaN {
      if rightNaN {
        return Ordering::Equal
      }

      return Ordering::Greater
    }

    if rightNaN {
      return Ordering::Less
    }

    if left is Int and right is Int {
      return left.compare(right)
    }

    let leftFloat = if left is Int { Float.new(left) } else { left }
    let rightFloat = if right is Int { Float.new(right) } else { right }
    leftFloat.compare(rightFloat)
  }

  /// Reads the functor text, treating list cells as ./2.
  @class
  private compoundFunctor(_ value: Dynamic) -> String {
    if value is LogicList {
      return "."
    }

    if value is Structure {
      return value.functor.toString
    }

    if value is ResolvedStructure {
      return value.functor.toString
    }
    value.predicateName.toString
  }

  /// Reads the arity, treating list cells as two-argument compounds.
  @class
  private compoundArity(_ value: Dynamic) -> Int {
    if value is LogicList {
      return if value.isNil { 0 } else { 2 }
    }
    value.arity
  }

  /// Reads a compound argument, including a list cell's head or tail.
  @class
  private compoundArgument(_ value: Dynamic, at index: Int) -> Dynamic {
    if value is LogicList {
      if value.isNil {
        return LogicList::Nil
      }

      if index == 0 {
        return value.head
      }

      return value.tail
    }
    value.argument(at: index)
  }

  /// Compares terms by category, arity, functor, and lexicographic arguments.
  /// Scoped variable identities and typed predicate identities break remaining ties.
  @class
  compare(
    _ left: Dynamic,
    _ right: Dynamic,
    _ leftScope: VariableScopeId,
    _ rightScope: VariableScopeId
  ) -> Ordering {
    let leftCategory = self.category(left)
    let rightCategory = self.category(right)

    if leftCategory != rightCategory {
      return leftCategory.compare(rightCategory)
    }

    if leftCategory == 0 {
      // Spelling is irrelevant: compare declaration identity, then invocation scope.
      let identityOrder = left.identity.orderKey.compare(right.identity.orderKey)

      if identityOrder != Ordering::Equal {
        return identityOrder
      }

      return leftScope.orderKey.compare(rightScope.orderKey)
    }

    if leftCategory == 1 {
      return self.compareNumbers(left, right)
    }

    if leftCategory == 2 {
      return self.atomText(left).compare(self.atomText(right))
    }

    let leftArity = self.compoundArity(left)
    let rightArity = self.compoundArity(right)

    if leftArity != rightArity {
      return leftArity.compare(rightArity)
    }

    let functorOrder = self.compoundFunctor(left).compare(self.compoundFunctor(right))

    if functorOrder != Ordering::Equal {
      return functorOrder
    }

    let mut index = 0

    while index < leftArity {
      let argumentOrder = self.compare(
        self.compoundArgument(left, at: index),
        self.compoundArgument(right, at: index),
        leftScope,
        rightScope
      )

      if argumentOrder != Ordering::Equal {
        return argumentOrder
      }
      index = index + 1
    }

    if left is Relationship and right is Relationship {
      // Same-name typed predicates can still be distinct declarations.
      return left.predicateIdentity.orderKey.compare(right.predicateIdentity.orderKey)
    }
    Ordering::Equal
  }

  /// Compares terms by category, arity, functor, and lexicographic arguments.
  /// Scoped variable identities and typed predicate identities break remaining ties.
  @class
  compare(_ left: Dynamic, _ right: Dynamic) -> Ordering {
    let scope = VariableScopeId.fresh
    self.compare(
      left,
      right,
      scope,
      scope
    )
  }
}

export TermOrder
