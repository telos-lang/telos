//! Ordered clause databases with persistent storage and explicit mutation.
//! Functional updates and snapshots return independent database handles.

from .sequence import LogicSequence

/// An ordered database with persistent clause storage. Functional updates
/// return an independent database; assert/retract explicitly update this one.
data KnowledgeBase private(
  mut clauses: LogicSequence<Dynamic>,
)

impl KnowledgeBase {
  /// Builds a database in the supplied clause order.
  @class
  of<*Clauses>(*clauses: Pack<*Clauses>) -> Self {
    KnowledgeBase(clauses: LogicSequence<Dynamic>.fromView(clauses.positionalView))
  }

  /// Creates an empty database.
  @class
  empty -> Self { KnowledgeBase(clauses: LogicSequence<Dynamic>.empty) }

  /// Returns the number of stored entries.
  size -> Int { clauses.size }

  /// Reports whether this database contains no clauses.
  isEmpty -> Bool { clauses.isEmpty }

  /// Reads a clause by its zero-based position.
  clause(at index: Int) -> Dynamic { clauses.at(index) }

  /// Shares the current immutable clause sequence with the resolver.
  internal clauseSequence -> LogicSequence<Dynamic> { clauses }

  /// Shares immutable storage. Later assertions affect only their own database.
  snapshot -> Self { KnowledgeBase(clauses: clauses) }

  /// Returns a new database with the clause tried after existing clauses.
  withClause(_ clause: Dynamic) -> Self {
    KnowledgeBase(clauses: clauses.appending(clause))
  }

  /// Returns a new database with the clause tried before existing clauses.
  withFirstClause(_ clause: Dynamic) -> Self {
    KnowledgeBase(clauses: clauses.prepending(clause))
  }

  /// Updates this database to try the clause before existing clauses.
  assertFirst(_ clause: Dynamic) -> Unit {
    clauses = clauses.prepending(clause)
    ()
  }

  /// Updates this database to try the clause after existing clauses.
  assertLast(_ clause: Dynamic) -> Unit {
    clauses = clauses.appending(clause)
    ()
  }

  /// Removes and returns the first matching clause, preserving other clause order.
  retractFirst(where predicate: (Dynamic) -> Bool) -> Option<Dynamic> {
    let mut prefix = LogicSequence<Dynamic>.empty
    let mut remaining = clauses

    while not remaining.isEmpty {
      let clause = remaining.first

      if predicate.call(clause) {
        // Restore the prefix's order while sharing the untouched suffix.
        clauses = prefix.reversed.followedBy(remaining.rest)
        return Option<Dynamic>::Some(clause)
      }
      prefix = prefix.prepending(clause)
      remaining = remaining.rest
    }
    Option<Dynamic>::None
  }

  /// Removes all clauses from this database handle.
  clear -> Unit {
    clauses = LogicSequence<Dynamic>.empty
    ()
  }

  /// Renders the value for diagnostics and examples.
  toString -> String { "KnowledgeBase(\(clauses))" }
}

export KnowledgeBase
