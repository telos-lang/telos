//! Public query facade and compatibility exports.
//! Execution lives in search; unification, evaluation, and answer cursors have
//! separate owning modules.

from .id import VariableScopeId
from .scope import (ScopedVariable, AnswerVariable, ScopedTerm)
from .substitution import Substitution
from .query import Query
from .base import KnowledgeBase
from .sequence import LogicSequence
from .search import SearchSession
from .search_limits import SearchLimits
from .solution import Solution
from .solution_stream import SolutionStream
from .errors import LogicError

/// Public query API over a live database handle.
/// SearchSession owns execution; solution streams use isolated database snapshots.
class LogicEngine {
  /// Search state shared by calls made through this engine.
  _search: SearchSession

  /// Creates an engine that observes the supplied database handle.
  @constructor
  new(_ knowledgeBase: KnowledgeBase) {
    _search = SearchSession.new(knowledgeBase)
  }

  /// Delegates scoped goals to the session owning counters and cut barriers.
  internal runGoals(
    _ goals: LogicSequence<Dynamic>,
    scope: VariableScopeId,
    limits config: SearchLimits
  ) -> Result<List<Solution>, LogicError> {
    _search.runGoals(goals, scope: scope, limits: config)
  }

  /// Runs a typed query with the supplied resource limits.
  private run<*Goals>(
    _ query: Query<*Goals>,
    _ limits: SearchLimits
  ) -> Result<List<Solution>, LogicError> {
    self.runGoals(query.goalSequence, scope: query.variableScope, limits: limits)
  }

  /// Collects proofs in clause order, returning evaluation errors to the caller.
  solve<*Goals>(_ query: Query<*Goals>) -> Result<List<Solution>, LogicError> {
    self.run(query, SearchLimits.unbounded)
  }

  /// Collects proofs in clause order, returning evaluation errors to the caller.
  solve<*Goals>(_ query: Query<*Goals>, limit maximum: Int) -> Result<List<Solution>, LogicError> {
    self.run(
      query,
      SearchLimits(maxSteps: 0, maxDepth: 0, maxSolutions: maximum)
    )
  }

  /// Collects proofs in clause order, returning evaluation errors to the caller.
  solve<*Goals>(
    _ query: Query<*Goals>,
    limits config: SearchLimits
  ) -> Result<List<Solution>, LogicError> {
    self.run(query, config)
  }

  /// Returns the first proof, or None when the query has no proof.
  solveFirst<*Goals>(_ query: Query<*Goals>) -> Result<Option<Solution>, LogicError> {
    match self.solve(query, limit: 1) {
      Result::Error(error) => Result<Option<Solution>, LogicError>::Error(error)
      Result::Ok(solutions) => {
        if solutions.isEmpty {
          Result<Option<Solution>, LogicError>::Ok(Option<Solution>::None)
        } else {
          Result<Option<Solution>, LogicError>::Ok(Option<Solution>::Some(solutions.at(0)))
        }
      }
    }
  }

  /// Reports whether a first proof exists, forwarding evaluation errors.
  proves<*Goals>(_ query: Query<*Goals>) -> Result<Bool, LogicError> {
    match self.solveFirst(query) {
      Result::Error(error) => Result<Bool, LogicError>::Error(error)
      Result::Ok(solution) => Result<Bool, LogicError>::Ok(solution.isSome)
    }
  }

  /// Creates an answer cursor over a snapshot of the current database.
  stream<*Goals>(_ query: Query<*Goals>) -> SolutionStream {
    SolutionStream.from(
      _search.snapshot,
      query.goalSequence,
      query.variableScope,
      SearchLimits.unbounded
    )
  }

  /// Creates an answer cursor over a snapshot of the current database.
  stream<*Goals>(_ query: Query<*Goals>, limits config: SearchLimits) -> SolutionStream {
    SolutionStream.from(
      _search.snapshot,
      query.goalSequence,
      query.variableScope,
      config
    )
  }
}

export (
  ScopedVariable,
  AnswerVariable,
  ScopedTerm,
  Substitution,
  Solution,
  SearchLimits,
  SolutionStream,
  LogicEngine,
)
