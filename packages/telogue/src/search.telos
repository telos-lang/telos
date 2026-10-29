//! Depth-first SLD scheduling with one owner for budgets and cut barriers.
//! Built-ins return outcomes; this module owns recursion and clause alternatives.

from .id import VariableScopeId
from .scope import ScopedTerm
from .substitution import Substitution
from .solution import Solution
from .search_limits import SearchLimits
from .scheduling import (PendingGoal, SearchSignal, Scheduling)
from .base import KnowledgeBase
from .sequence import LogicSequence
from .predicate import Relationship
from .term import Structure
from .rule import Rule
from .errors import LogicError
from .goals.builtins import Builtins
from .goals.outcome import GoalOutcome
from .control import (
  SucceedGoal, FailGoal, CutGoal,
  UnifyGoal, DisequalGoal,
  NegationGoal, OnceGoal, DisjunctionGoal,
)

/// Owns the database handle, step counter, and cut barriers for repeated queries.
class SearchSession {
  /// The live database handle used by fresh queries.
  _knowledgeBase: KnowledgeBase

  /// Distinguishes the cut boundary of each invocation.
  mut _nextBarrier: Int

  /// Shared by nested control searches, reset at each top-level query.
  mut _steps: Int

  /// Creates the search state for one database handle.
  @constructor
  new(_ knowledgeBase: KnowledgeBase) {
    _knowledgeBase = knowledgeBase
    _nextBarrier = 0
    _steps = 0
  }

  /// Creates isolated search state over a snapshot of this session's database.
  internal snapshot -> SearchSession { SearchSession.new(_knowledgeBase.snapshot) }

  /// Allocates the cut boundary for one predicate or control invocation.
  private freshBarrier -> Int {
    _nextBarrier = _nextBarrier + 1
    _nextBarrier
  }

  /// Wraps an evaluation error in the search result type.
  private searchError(_ error: LogicError) -> Result<SearchSignal, LogicError> {
    Result<SearchSignal, LogicError>::Error(error)
  }

  /// Starts a fresh search over scoped goals and resets the per-search step count.
  internal runGoals(
    _ goals: LogicSequence<Dynamic>,
    scope: VariableScopeId,
    limits config: SearchLimits
  ) -> Result<List<Solution>, LogicError> {
    _steps = 0
    let barrier = self.freshBarrier
    let pendingGoals = Scheduling.pending(
      goals,
      scope: scope,
      barrier: barrier
    )
    let solutions = List<Solution>.new()
    let result = self.search(
      pendingGoals,
      Substitution.new(),
      scope,
      into: solutions,
      limits: config,
      depth: 0
    )

    match result {
      Result::Ok(_) => Result<List<Solution>, LogicError>::Ok(solutions)
      Result::Error(error) => Result<List<Solution>, LogicError>::Error(error)
    }
  }

  /// Resolves the leftmost goal and explores alternatives depth-first.
  /// Cut signals travel outward until the owning invocation consumes them.
  private search(
    _ goals: LogicSequence<PendingGoal>,
    _ substitution: Substitution,
    _ queryScope: VariableScopeId,
    into solutions: List<Solution>,
    limits: SearchLimits,
    depth: Int
  ) -> Result<SearchSignal, LogicError> {
    // Nested searches charge the same counter; limits only validate its value.
    _steps = _steps + 1

    match limits.check(steps: _steps, depth: depth) {
      Result::Error(error) => {
        return self.searchError(error)
      }
      Result::Ok(_) => { () }
    }

    if goals.isEmpty {
      solutions.append(Solution.from(substitution, scope: queryScope))

      if limits.maxSolutions > 0 and solutions.size >= limits.maxSolutions {
        return Result<SearchSignal, LogicError>::Ok(SearchSignal::Stop)
      }

      return Result<SearchSignal, LogicError>::Ok(SearchSignal::Continue)
    }

    let selected = goals.first
    let remaining = goals.rest
    let goal = substitution.dereference(selected.term).raw

    // Built-ins produce branch outcomes; only this scheduler resumes a conjunction.
    match Builtins.evaluate(goal, in: substitution, scope: selected.term.scope) {
      GoalOutcome::Error(error) => { return self.searchError(error) }
      GoalOutcome::Failed => { return Result<SearchSignal, LogicError>::Ok(SearchSignal::Continue) }
      GoalOutcome::Proved(branch) => {
        return self.search(
          remaining,
          branch,
          queryScope,
          into: solutions,
          limits: limits,
          depth: depth + 1
        )
      }
      GoalOutcome::Unsupported => { () }
    }

    if goal is SucceedGoal {
      return self.search(
        remaining,
        substitution,
        queryScope,
        into: solutions,
        limits: limits,
        depth: depth + 1
      )
    }

    if goal is FailGoal {
      return Result<SearchSignal, LogicError>::Ok(SearchSignal::Continue)
    }

    if goal is CutGoal {
      // Run the suffix first; even a failing suffix must carry commitment back.
      let afterCut = self.search(
        remaining,
        substitution,
        queryScope,
        into: solutions,
        limits: limits,
        depth: depth + 1
      )

      match afterCut {
        Result::Error(error) => {
          return self.searchError(error)
        }
        Result::Ok(signal) => {
          let propagated = match signal {
            SearchSignal::Continue => SearchSignal::Cut(selected.barrier)
            SearchSignal::Cut(barrier) => SearchSignal::Cut(barrier)
            SearchSignal::Stop => SearchSignal::Stop
          }

          return Result<SearchSignal, LogicError>::Ok(propagated)
        }
      }
    }

    if goal is UnifyGoal {
      let branch = substitution.copy

      if branch.unify(
        ScopedTerm(value: goal.left, scope: selected.term.scope),
        with: ScopedTerm(value: goal.right, scope: selected.term.scope)
      ) {
        return self.search(
          remaining,
          branch,
          queryScope,
          into: solutions,
          limits: limits,
          depth: depth + 1
        )
      }

      return Result<SearchSignal, LogicError>::Ok(SearchSignal::Continue)
    }

    if goal is DisequalGoal {
      // This is an immediate trial, not a constraint retained for later goals.
      let trial = substitution.copy

      if trial.unify(
        ScopedTerm(value: goal.left, scope: selected.term.scope),
        with: ScopedTerm(value: goal.right, scope: selected.term.scope)
      ) {
        return Result<SearchSignal, LogicError>::Ok(SearchSignal::Continue)
      }

      return self.search(
        remaining,
        substitution,
        queryScope,
        into: solutions,
        limits: limits,
        depth: depth + 1
      )
    }

    if goal is NegationGoal {
      // Trial bindings and cuts stay inside the nested invocation.
      let nestedSolutions = List<Solution>.new()
      let nestedBarrier = self.freshBarrier

      match self.search(
        Scheduling.pending(goal.goals, scope: selected.term.scope, barrier: nestedBarrier),
        substitution.copy,
        queryScope,
        into: nestedSolutions,
        limits: SearchLimits(maxSteps: limits.maxSteps, maxDepth: limits.maxDepth, maxSolutions: 1),
        depth: depth + 1
      ) {
        Result::Error(error) => {
          return self.searchError(error)
        }
        Result::Ok(_) => {
          if not nestedSolutions.isEmpty {
            return Result<SearchSignal, LogicError>::Ok(SearchSignal::Continue)
          }

          return self.search(
            remaining,
            substitution,
            queryScope,
            into: solutions,
            limits: limits,
            depth: depth + 1
          )
        }
      }
    }

    if goal is OnceGoal {
      // Retain only the first nested proof, then resume the outer conjunction.
      let nestedSolutions = List<Solution>.new()
      let nestedBarrier = self.freshBarrier

      match self.search(
        Scheduling.pending(goal.goals, scope: selected.term.scope, barrier: nestedBarrier),
        substitution.copy,
        queryScope,
        into: nestedSolutions,
        limits: SearchLimits(maxSteps: limits.maxSteps, maxDepth: limits.maxDepth, maxSolutions: 1),
        depth: depth + 1
      ) {
        Result::Error(error) => {
          return self.searchError(error)
        }
        Result::Ok(_) => {
          if nestedSolutions.isEmpty {
            return Result<SearchSignal, LogicError>::Ok(SearchSignal::Continue)
          }

          return self.search(
            remaining,
            nestedSolutions.at(0).state,
            queryScope,
            into: solutions,
            limits: limits,
            depth: depth + 1
          )
        }
      }
    }

    if goal is DisjunctionGoal {
      // Each alternative starts from the same history and keeps the caller's cut barrier.
      let mut branchIndex = 0

      while branchIndex < goal.branches.size {
        let branchGoals = Scheduling.prepend(
          goal.branches.at(branchIndex),
          scope: selected.term.scope,
          barrier: selected.barrier,
          before: remaining
        )
        let signal = self.search(
          branchGoals,
          substitution.copy,
          queryScope,
          into: solutions,
          limits: limits,
          depth: depth + 1
        )

        match signal {
          Result::Error(error) => {
            return self.searchError(error)
          }
          Result::Ok(SearchSignal::Continue) => { () }
          Result::Ok(SearchSignal::Cut(barrier)) => {
            return Result<SearchSignal, LogicError>::Ok(SearchSignal::Cut(barrier))
          }
          Result::Ok(SearchSignal::Stop) => {
            return Result<SearchSignal, LogicError>::Ok(SearchSignal::Stop)
          }
        }
        branchIndex = branchIndex + 1
      }

      return Result<SearchSignal, LogicError>::Ok(SearchSignal::Continue)
    }

    if goal.is(Relationship) or goal is Structure {
      let invocationBarrier = self.freshBarrier
      let mut clauses = _knowledgeBase.clauseSequence

      while not clauses.isEmpty {
        let clause = clauses.first
        clauses = clauses.rest
        let clauseScope = VariableScopeId.fresh

        // Standardize every clause invocation apart, including recursive calls.
        let branch = substitution.copy
        let mut head: Dynamic = clause
        let mut body = LogicSequence<Dynamic>.empty

        if clause.is(Rule) {
          head = clause.head
          let mut bodyIndex = 0

          while bodyIndex < clause.size {
            body = body.prepending(clause.goal(at: bodyIndex))
            bodyIndex = bodyIndex + 1
          }
        }

        if branch.unify(
          ScopedTerm(value: goal, scope: selected.term.scope),
          with: ScopedTerm(value: head, scope: clauseScope)
        ) {
          let next = Scheduling.prepend(
            body.reversed,
            scope: clauseScope,
            barrier: invocationBarrier,
            before: remaining
          )
          let signal = self.search(
            next,
            branch,
            queryScope,
            into: solutions,
            limits: limits,
            depth: depth + 1
          )

          match signal {
            Result::Error(error) => {
              return self.searchError(error)
            }
            Result::Ok(SearchSignal::Continue) => { () }
            Result::Ok(SearchSignal::Stop) => {
              return Result<SearchSignal, LogicError>::Ok(SearchSignal::Stop)
            }
            Result::Ok(SearchSignal::Cut(barrier)) => {
              // Commit this invocation, then let the caller try its alternatives.

              if barrier == invocationBarrier {
                return Result<SearchSignal, LogicError>::Ok(SearchSignal::Continue)
              }

              return Result<SearchSignal, LogicError>::Ok(SearchSignal::Cut(barrier))
            }
          }
        }
      }
    }
    Result<SearchSignal, LogicError>::Ok(SearchSignal::Continue)
  }
}

export SearchSession
