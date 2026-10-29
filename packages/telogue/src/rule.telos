//! Horn clauses with a head and an immutable, ordered Tuple body.

from .clause import Clause

/// A Horn clause whose head is proved by its ordered conjunction of body goals.
data Rule<Head, *Body> {
  head: Head,
  body: Tuple<*Body>,
}

impl<Head, *Body> Rule<Head, *Body> {
  /// Returns the number of stored entries.
  size -> Int { body.size }

  /// Reports whether the rule has an empty body.
  isFact -> Bool { size == 0 }

  /// Reads a zero-based body goal.
  goal(at index: Int) -> Dynamic { body[index] }

  /// Renders the value for diagnostics and examples.
  toString -> String { "Rule(\(head) :- \(body))" }
}

impl<Head, *Body> Clause for Rule<Head, *Body> {}

export Rule
