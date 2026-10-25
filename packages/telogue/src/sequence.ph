//! Persistent ordered storage for clauses, goals, and compound arguments.
//! Nodes are immutable; List conversions copy containers and share their elements.

from universe.collections.pack import PositionalPackView

/// One immutable link, or the empty tail, in persistent ordered storage.
data SequenceNode<T> {
  /// The end of a sequence.
  Empty

  /// One value and the immutable nodes that follow it.
  Entry(_ value: T, _ rest: SequenceNode<T>)
}

/// Immutable ordered storage for logic programs and search continuations.
/// Prepending and taking a tail share existing nodes. Elements are not cloned.
data LogicSequence<T> private(
  nodes: SequenceNode<T>,
  /// Cached length, maintained by construction and persistent updates.
  count: Int,
)

impl<T> LogicSequence<T> {
  /// Creates an empty immutable sequence.
  @class
  empty -> Self { LogicSequence<T>(nodes: SequenceNode<T>::Empty, count: 0) }

  /// Copies a mutable List into immutable nodes, retaining element identity.
  @class
  fromList(_ values: List<T>) -> Self {
    let mut result = self.empty
    let mut index = values.size - 1

    while index >= 0 {
      result = result.prepending(values.at(index))
      index = index - 1
    }
    result
  }

  /// Copies positional Pack entries in encounter order into immutable nodes.
  @class
  fromView(_ view: PositionalPackView<Dynamic>) -> LogicSequence<Dynamic> {
    let mut reversed = LogicSequence<Dynamic>.empty
    let mut remaining = view

    while true {
      match remaining {
        PositionalPackView::Empty => {
          // The traversal accumulated in reverse to make each prepend constant-time.
          return reversed.reversed
        }
        PositionalPackView::Entry(value, rest) => {
          reversed = reversed.prepending(value)
          remaining = rest.positionalView
        }
      }
    }
    reversed.reversed
  }

  /// Returns the number of stored entries.
  size -> Int { count }

  /// Reports whether the sequence contains no entries.
  isEmpty -> Bool { count == 0 }

  /// Reads the first entry, raising IndexError on an empty sequence.
  first -> T {
    match nodes {
      SequenceNode::Empty => { IndexError.new("empty logic sequence").raise() }
      SequenceNode::Entry(value, _) => value
    }
  }

  /// Shares the tail nodes, raising IndexError on an empty sequence.
  rest -> Self {
    match nodes {
      SequenceNode::Empty => { IndexError.new("empty logic sequence").raise() }
      SequenceNode::Entry(_, tail) => LogicSequence<T>(nodes: tail, count: count - 1)
    }
  }

  /// Reads a zero-based entry by linear traversal, rejecting invalid indices.
  at(_ index: Int) -> T {
    if index < 0 or index >= count {
      IndexError.new("logic sequence index out of bounds").raise()
    }

    let mut remaining = self
    let mut offset = index

    while offset > 0 {
      remaining = remaining.rest
      offset = offset - 1
    }
    remaining.first
  }

  /// Returns a new first node sharing this sequence as its tail.
  prepending(_ value: T) -> Self {
    LogicSequence<T>(nodes: SequenceNode<T>::Entry(value, nodes), count: count + 1)
  }

  /// Copies nodes into reverse encounter order.
  reversed -> Self {
    let mut result = LogicSequence<T>.empty
    let mut remaining = self

    while not remaining.isEmpty {
      result = result.prepending(remaining.first)
      remaining = remaining.rest
    }
    result
  }

  /// Copies this prefix and shares the supplied suffix.
  followedBy(_ suffix: Self) -> Self {
    let mut result = suffix
    let mut remaining = self.reversed

    // Only the prefix is copied; result keeps the original suffix as its tail.
    while not remaining.isEmpty {
      result = result.prepending(remaining.first)
      remaining = remaining.rest
    }
    result
  }

  /// Copies this sequence and appends one entry.
  appending(_ value: T) -> Self {
    self.followedBy(LogicSequence<T>.empty.prepending(value))
  }

  /// An independent mutable container for callers that need List APIs.
  toList -> List<T> {
    let result = List<T>.withCapacity(count)
    let mut remaining = self

    while not remaining.isEmpty {
      result.append(remaining.first)
      remaining = remaining.rest
    }
    result
  }

  /// Renders the value for diagnostics and examples.
  toString -> String { self.toList.toString }
}

export LogicSequence
