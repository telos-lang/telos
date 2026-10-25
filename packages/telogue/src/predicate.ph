//! Typed predicate declarations and their applied relationships.
//! A relationship is a callable goal or a fact; when adds a Horn-rule body.

from prolog.id import PredicateId
from .term import Term
from .goal import Goal
from .clause import Clause
from .rule import Rule
from universe.collections.pack import PositionalPackView

/// A fresh predicate declaration parameterized by its argument type Pack.
data Predicate<*Ts> private(
  id: PredicateId,
  name: Symbol,
)

impl<*Ts> Predicate<*Ts> {
  /// Declares a fresh predicate identity with the supplied display name.
  @class
  named(name: Symbol) -> Self {
    Predicate<*Ts>(
      id: PredicateId.fresh,
      name: name
    )
  }

  /// Applies typed arguments to create a relationship goal.
  call(
    *args: Pack<*(Ts::Map<Term>)>
  ) -> Relationship<*Ts> {
    Relationship<*Ts>(
      predicate: self,
      args: args
    )
  }

  /// Returns the identity used to distinguish predicate declarations.
  identity -> PredicateId { id }

  /// Returns the predicate's display label.
  symbol -> Symbol { name }

  /// Renders the value for diagnostics and examples.
  toString -> String { "\(name)" }
}

/// A typed predicate application that can act as either a goal or a fact.
data Relationship<*Ts> {
  predicate: Predicate<*Ts>,
  args: Pack<*(Ts::Map<Term>)>,
}

impl<*Ts> Relationship<*Ts> {
  /// head.when((first, second)) reads as a Horn clause: head :- first, second.
  /// A relationship by itself is already a fact in KnowledgeBase.of.
  when<*Body>(_ body: Tuple<*Body>) -> Rule<Relationship<*Ts>, *Body> {
    Rule<Relationship<*Ts>, *Body>(head: self, body: body)
  }

  /// Renders the value for diagnostics and examples.
  toString -> String {
    let mut text = "\(predicateName)("
    let mut index = 0

    while index < args.size {
      if index > 0 {
        text = text + ", "
      }
      text = text + self.argument(at: index).toString
      index = index + 1
    }
    text + ")"
  }

  /// Traverses a positional Pack view to the requested argument.
  argumentIn(_ view: PositionalPackView<Dynamic>, at index: Int) -> Dynamic {
    match view {
      PositionalPackView::Entry(value, rest) => {
        if index == 0 { value } else {
          self.argumentIn(rest.positionalView, at: index - 1)
        }
      }
      PositionalPackView::Empty => { IndexError.new("relationship argument out of bounds").raise() }
    }
  }

  /// Reads a zero-based positional argument, rejecting negative indices.
  argument(at index: Int) -> Dynamic {
    if index < 0 {
      IndexError.new("relationship argument out of bounds").raise()
    }
    self.argumentIn(args.positionalView, at: index)
  }

  /// Returns the called predicate's identity.
  predicateIdentity -> PredicateId { predicate.id }

  /// Returns the called predicate's display label.
  predicateSymbol -> Symbol { predicate.name }
}

impl<*Ts> Goal for Relationship<*Ts> {
  /// Exposes predicate identity through the Goal interface.
  predicateId -> PredicateId { predicate.id }

  /// Exposes the predicate display name through the Goal interface.
  predicateName -> Symbol { predicate.name }

  /// Returns the number of supplied arguments.
  arity -> Int { args.size }

  /// Reads a zero-based positional argument, rejecting negative indices.
  argument(at index: Int) -> Dynamic {
    if index < 0 {
      IndexError.new("relationship argument out of bounds").raise()
    }
    self.argumentIn(args.positionalView, at: index)
  }
}

impl<*Ts> Clause for Relationship<*Ts> {}

export (Predicate, Relationship)
