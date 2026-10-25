//! Typed logic-variable unions, symbolic compounds, and Prolog list cells.
//! Compound argument storage is immutable; answer compounds are reified values.

from .variable import Variable
from .sequence import LogicSequence

/// Either a concrete value of T or a typed logic variable.
type Term<T> = T | Variable<T>

/// A dynamically shaped first-order term. Relationships retain typed predicate
/// identity; Structure is the symbolic functor form used for ordinary Prolog
/// compound data such as point(1, 2).
data Structure private(
  name: Symbol,
  arguments: LogicSequence<Dynamic>,
)

impl Structure {
  /// Copies argument storage so later List changes cannot alter the compound.
  @class
  fromList(_ name: Symbol, _ arguments: List<Dynamic>) -> Self {
    Structure(name: name, arguments: LogicSequence<Dynamic>.fromList(arguments))
  }

  /// Builds a symbolic compound from positional arguments.
  @class
  named<*Arguments>(_ name: Symbol, *arguments: Pack<*Arguments>) -> Self {
    let values = LogicSequence<Dynamic>.fromView(arguments.positionalView)
    Structure(name: name, arguments: values)
  }

  /// Returns the compound's symbolic name.
  functor -> Symbol { name }

  /// Returns the number of compound arguments.
  arity -> Int { arguments.size }

  /// Reads a zero-based compound argument.
  argument(at index: Int) -> Dynamic { arguments.at(index) }

  /// Renders the value for diagnostics and examples.
  toString -> String { "\(name)(\(arguments.toList.join(", ")))" }
}

/// Proper and improper Prolog lists. The tail of Cons is intentionally Dynamic
/// so open lists can end in a Variable and improper lists remain representable.
data LogicList {
  /// The closed empty list, also used as a proper list's final tail.
  Nil

  /// A head and a list, variable, or improper value in tail position.
  Cons(_ head: Dynamic, _ tail: Dynamic)
}

impl LogicList {
  /// Returns the empty logic list.
  @class
  empty -> LogicList { LogicList::Nil }

  /// A proper Prolog list. Use cons(..., onto: tail) for an open list.
  @class
  of<*Values>(*values: Pack<*Values>) -> LogicList {
    let mut remaining = LogicSequence<Dynamic>.fromView(values.positionalView).reversed
    let mut result: LogicList = LogicList::Nil

    while not remaining.isEmpty {
      result = LogicList::Cons(remaining.first, result)
      remaining = remaining.rest
    }
    result
  }

  /// Creates one list cell; the tail may be a list, variable, or improper value.
  @class
  cons(_ head: Dynamic, onto tail: Dynamic) -> LogicList {
    LogicList::Cons(head, tail)
  }

  /// Builds a proper logic list from a mutable List's current contents.
  @class
  from(_ values: List<Dynamic>) -> LogicList {
    let mut result: LogicList = LogicList::Nil
    let mut index = values.size - 1

    while index >= 0 {
      result = LogicList::Cons(values.at(index), result)
      index = index - 1
    }
    result
  }

  /// Reports whether this value is the empty list.
  isNil -> Bool {
    match self {
      LogicList::Nil => true
      LogicList::Cons(_, _) => false
    }
  }

  /// Reads the first element, raising IndexError on the empty list.
  head -> Dynamic {
    match self {
      LogicList::Nil => { IndexError.new("empty logic list has no head").raise() }
      LogicList::Cons(head, _) => head
    }
  }

  /// Reads the remaining list or open/improper tail, raising on the empty list.
  tail -> Dynamic {
    match self {
      LogicList::Nil => { IndexError.new("empty logic list has no tail").raise() }
      LogicList::Cons(_, tail) => tail
    }
  }

  /// Renders the value for diagnostics and examples.
  toString -> String {
    let mut text = "["
    let mut remaining: Dynamic = self
    let mut first = true

    // Walk proper cells iteratively, then render any open or improper tail once.
    while remaining is LogicList {
      let list: LogicList = remaining

      if list.isNil {
        return text + "]"
      }

      if not first {
        text = text + ", "
      }
      text = text + list.head.toString
      first = false
      remaining = list.tail
    }
    text + " | " + remaining.toString + "]"
  }
}

/// Reified compound data returned in answers. Its arguments have already been
/// recursively dereferenced and therefore never contain engine-owned terms.
data ResolvedStructure private(
  name: Symbol,
  arguments: LogicSequence<Dynamic>,
)

impl ResolvedStructure {
  /// Copies argument storage so later List changes cannot alter the compound.
  @class
  internal fromList(_ name: Symbol, _ arguments: List<Dynamic>) -> Self {
    ResolvedStructure(name: name, arguments: LogicSequence<Dynamic>.fromList(arguments))
  }

  /// Returns the compound's symbolic name.
  functor -> Symbol { name }

  /// Returns the number of compound arguments.
  arity -> Int { arguments.size }

  /// Reads a zero-based compound argument.
  argument(at index: Int) -> Dynamic { arguments.at(index) }

  /// Renders the value for diagnostics and examples.
  toString -> String { "\(name)(\(arguments.toList.join(", ")))" }
}

export (Term, Structure, LogicList, ResolvedStructure)
