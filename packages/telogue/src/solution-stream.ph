//! Answer enumeration by bounded-prefix replay over a captured database.
//! The cursor owns only its answer position; SearchSession owns search execution.

from .id import VariableScopeId
from .sequence import LogicSequence
from .search import SearchSession
from .search_limits import SearchLimits
from .solution import Solution
from .errors import LogicError

/// A mutable answer position over immutable goals and a database snapshot.
/// Each next call replays a bounded prefix rather than retaining a search stack.
data SolutionStream private(
  search: SearchSession,
  goals: LogicSequence<Dynamic>,
  scope: VariableScopeId,
  limits: SearchLimits,
  /// Next zero-based answer index; -1 marks normal exhaustion.
  mut position: Int,
)

impl SolutionStream {
  /// Creates an answer cursor positioned before the first proof.
  @class
  internal from(
    _ search: SearchSession,
    _ goals: LogicSequence<Dynamic>,
    _ scope: VariableScopeId,
    _ limits: SearchLimits
  ) -> Self {
    SolutionStream(
      search: search,
      goals: goals,
      scope: scope,
      limits: limits,
      position: 0
    )
  }

  /// Returns the next answer by replaying a bounded prefix of the captured query.
  next -> Result<Option<Solution>, LogicError> {
    if position < 0 {
      return Result<Option<Solution>, LogicError>::Ok(Option<Solution>::None)
    }

    if limits.maxSolutions > 0 and position >= limits.maxSolutions {
      position = -1
      return Result<Option<Solution>, LogicError>::Ok(Option<Solution>::None)
    }

    let wanted = position + 1

    // Replay the shortest prefix containing the next answer against the snapshot.
    let searchLimits = SearchLimits(
      maxSteps: limits.maxSteps,
      maxDepth: limits.maxDepth,
      maxSolutions: wanted
    )

    match self.search.runGoals(self.goals, scope: self.scope, limits: searchLimits) {
      Result::Error(error) => Result<Option<Solution>, LogicError>::Error(error)
      Result::Ok(solutions) => {
        if position >= solutions.size {
          position = -1
          return Result<Option<Solution>, LogicError>::Ok(Option<Solution>::None)
        }

        let solution = solutions.at(position)
        position = position + 1
        Result<Option<Solution>, LogicError>::Ok(Option<Solution>::Some(solution))
      }
    }
  }

  /// Consumes remaining answers, optionally stopping at a collection limit.
  collect -> Result<List<Solution>, LogicError> {
    let result = List<Solution>.new()

    while true {
      match self.next {
        Result::Error(error) => {
          return Result<List<Solution>, LogicError>::Error(error)
        }
        Result::Ok(option) => {
          match option {
            Option::Some(solution) => { result.append(solution) }
            Option::None => {
              return Result<List<Solution>, LogicError>::Ok(result)
            }
          }
        }
      }
    }
    Result<List<Solution>, LogicError>::Ok(result)
  }

  /// Consumes remaining answers, optionally stopping at a collection limit.
  collect(limit maximum: Int) -> Result<List<Solution>, LogicError> {
    if maximum <= 0 {
      return self.collect
    }

    let result = List<Solution>.new()

    while result.size < maximum {
      match self.next {
        Result::Error(error) => {
          return Result<List<Solution>, LogicError>::Error(error)
        }
        Result::Ok(option) => {
          match option {
            Option::Some(solution) => { result.append(solution) }
            Option::None => {
              return Result<List<Solution>, LogicError>::Ok(result)
            }
          }
        }
      }
    }
    Result<List<Solution>, LogicError>::Ok(result)
  }
}

export SolutionStream
