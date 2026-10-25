//! Value constructors for Prolog control and built-in goals.
//! Queries describe conjunctions; the engine interprets these values during search.

from .query import Query
from .arithmetic import ArithmeticExpr
from .sequence import LogicSequence

/// A goal that continues the current conjunction.
class SucceedGoal {
  /// Creates the control goal value.
  @constructor
  new() {}
}

/// A goal that rejects the current branch.
class FailGoal {
  /// Creates the control goal value.
  @constructor
  new() {}
}

/// A goal that commits choices within the owning invocation.
class CutGoal {
  /// Creates the control goal value.
  @constructor
  new() {}
}

/// An equality goal that may extend the branch substitution.
data UnifyGoal(left: Dynamic, right: Dynamic)

/// An immediate non-unifiability test without retained constraints.
data DisequalGoal(left: Dynamic, right: Dynamic)

/// A conjunction whose lack of a proof makes this goal succeed.
data NegationGoal(goals: LogicSequence<Dynamic>)

/// A conjunction restricted to its first proof.
data OnceGoal(goals: LogicSequence<Dynamic>)

/// Ordered alternative conjunctions, each tried from the same binding history.
data DisjunctionGoal(branches: LogicSequence<LogicSequence<Dynamic>>)

/// An arithmetic expression whose evaluated value is unified with a target.
data ArithmeticIsGoal(target: Dynamic, expression: ArithmeticExpr)

/// A numeric relation between two arithmetic expressions.
data NumericComparisonGoal(operator: Symbol, left: ArithmeticExpr, right: ArithmeticExpr)

/// A strict-identity or standard-order relation without new bindings.
data TermComparisonGoal(operator: Symbol, left: Dynamic, right: Dynamic)

/// A goal relating two terms to their standard-order symbol.
data CompareTermsGoal(order: Dynamic, left: Dynamic, right: Dynamic)

/// A runtime kind or groundness test on a dereferenced term.
data TermPredicateGoal(kind: Symbol, term: Dynamic)

/// A goal selecting a one-based argument from a compound term.
data ArgGoal(index: Dynamic, term: Dynamic, argument: Dynamic)

/// A relation between a term, its functor, and its arity.
data FunctorGoal(term: Dynamic, functor: Dynamic, arity: Dynamic)

/// A relation between a term and its functor-and-arguments list.
data UnivGoal(term: Dynamic, components: Dynamic)

/// A goal copying a term with fresh, consistently shared variables.
data CopyTermGoal(term: Dynamic, copy: Dynamic)

/// A goal collecting distinct unbound variables in encounter order.
data TermVariablesGoal(term: Dynamic, variables: Dynamic)

/// Constructors for Prolog's control and built-in goals. They are values in the
/// same goal stream as relationships, so control remains explicit in SLD search.
class Goals {
  /// Constructs true: continue with the remaining goals.
  @class
  succeed -> SucceedGoal { SucceedGoal.new() }

  /// Constructs fail: reject this branch without producing an error.
  @class
  fail -> FailGoal { FailGoal.new() }

  /// Constructs cut: commit choices within the owning invocation.
  @class
  cut -> CutGoal { CutGoal.new() }

  /// Constructs an equality goal that may bind variables and performs an occurs check.
  @class
  unify(_ left: Dynamic, with right: Dynamic) -> UnifyGoal {
    UnifyGoal(left: left, right: right)
  }

  /// Constructs an equality goal that may bind variables and performs an occurs check.
  @class
  unify(_ left: Dynamic, _ right: Dynamic) -> UnifyGoal {
    self.unify(left, with: right)
  }

  /// Constructs an immediate non-unifiability test; it does not retain a constraint.
  @class
  disequal(_ left: Dynamic, with right: Dynamic) -> DisequalGoal {
    DisequalGoal(left: left, right: right)
  }

  /// Constructs an immediate non-unifiability test; it does not retain a constraint.
  @class
  disequal(_ left: Dynamic, _ right: Dynamic) -> DisequalGoal {
    self.disequal(left, with: right)
  }

  /// Constructs negation-as-failure with isolated trial bindings.
  @class
  not<*Goals>(_ query: Query<*Goals>) -> NegationGoal {
    NegationGoal(goals: query.goalSequence)
  }

  /// Constructs a goal retaining only the first proof of the supplied conjunction.
  @class
  once<*Goals>(_ query: Query<*Goals>) -> OnceGoal {
    OnceGoal(goals: query.goalSequence)
  }

  /// Constructs a disjunction, trying the left conjunction before the right.
  @class
  either(
    _ left: List<Dynamic>,
    alternative right: List<Dynamic>
  ) -> DisjunctionGoal {
    DisjunctionGoal(branches: LogicSequence<LogicSequence<Dynamic>>.empty
      .prepending(LogicSequence<Dynamic>.fromList(right))
      .prepending(LogicSequence<Dynamic>.fromList(left)))
  }

  /// Disjunction of conjunctions: either (left goals) or (right goals).
  @class
  either<*Left, *Right>(
    _ left: Query<*Left>,
    alternative right: Query<*Right>
  ) -> DisjunctionGoal {
    DisjunctionGoal(branches: LogicSequence<LogicSequence<Dynamic>>.empty
      .prepending(right.goalSequence)
      .prepending(left.goalSequence))
  }

  /// Constructs an arithmetic evaluation goal that unifies its result with the target.
  @class
  is(_ target: Dynamic, _ expression: ArithmeticExpr) -> ArithmeticIsGoal {
    ArithmeticIsGoal(target: target, expression: expression)
  }

  /// Tests whether the left evaluated number is less than the right.
  @class
  numericLess(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> NumericComparisonGoal {
    NumericComparisonGoal(operator: #less, left: left, right: right)
  }

  /// Tests whether the left evaluated number is at most the right.
  @class
  numericLessEqual(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> NumericComparisonGoal {
    NumericComparisonGoal(operator: #lessEqual, left: left, right: right)
  }

  /// Tests whether the left evaluated number is greater than the right.
  @class
  numericGreater(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> NumericComparisonGoal {
    NumericComparisonGoal(operator: #greater, left: left, right: right)
  }

  /// Tests whether the left evaluated number is at least the right.
  @class
  numericGreaterEqual(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> NumericComparisonGoal {
    NumericComparisonGoal(operator: #greaterEqual, left: left, right: right)
  }

  /// Tests numeric equality after evaluating both expressions.
  @class
  numericEqual(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> NumericComparisonGoal {
    NumericComparisonGoal(operator: #equal, left: left, right: right)
  }

  /// Tests numeric inequality after evaluating both expressions.
  @class
  numericNotEqual(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> NumericComparisonGoal {
    NumericComparisonGoal(operator: #notEqual, left: left, right: right)
  }

  /// Tests standard term order without binding variables.
  @class
  termLess(_ left: Dynamic, _ right: Dynamic) -> TermComparisonGoal {
    TermComparisonGoal(operator: #less, left: left, right: right)
  }

  /// Tests standard term order, accepting equality.
  @class
  termLessEqual(_ left: Dynamic, _ right: Dynamic) -> TermComparisonGoal {
    TermComparisonGoal(operator: #lessEqual, left: left, right: right)
  }

  /// Tests reverse standard term order without binding variables.
  @class
  termGreater(_ left: Dynamic, _ right: Dynamic) -> TermComparisonGoal {
    TermComparisonGoal(operator: #greater, left: left, right: right)
  }

  /// Tests reverse standard term order, accepting equality.
  @class
  termGreaterEqual(_ left: Dynamic, _ right: Dynamic) -> TermComparisonGoal {
    TermComparisonGoal(operator: #greaterEqual, left: left, right: right)
  }

  /// Tests strict term identity without binding variables.
  @class
  termEqual(_ left: Dynamic, _ right: Dynamic) -> TermComparisonGoal {
    TermComparisonGoal(operator: #equal, left: left, right: right)
  }

  /// Tests the negation of strict term identity.
  @class
  termNotEqual(_ left: Dynamic, _ right: Dynamic) -> TermComparisonGoal {
    TermComparisonGoal(operator: #notEqual, left: left, right: right)
  }

  /// Unifies order with less, equal, or greater under standard term ordering.
  @class
  compare(_ order: Dynamic, _ left: Dynamic, _ right: Dynamic) -> CompareTermsGoal {
    CompareTermsGoal(order: order, left: left, right: right)
  }

  /// Tests whether the dereferenced term is unbound.
  @class
  isVariable(_ term: Dynamic) -> TermPredicateGoal {
    TermPredicateGoal(kind: #var, term: term)
  }

  /// Tests whether the dereferenced term is instantiated.
  @class
  isNonVariable(_ term: Dynamic) -> TermPredicateGoal {
    TermPredicateGoal(kind: #nonvar, term: term)
  }

  /// Tests whether the term is a Symbol or the empty logic list.
  @class
  isAtom(_ term: Dynamic) -> TermPredicateGoal {
    TermPredicateGoal(kind: #atom, term: term)
  }

  /// Tests whether the term is an Int or Float.
  @class
  isNumber(_ term: Dynamic) -> TermPredicateGoal {
    TermPredicateGoal(kind: #number, term: term)
  }

  /// Tests whether the term is compound data or a nonempty logic list.
  @class
  isCompound(_ term: Dynamic) -> TermPredicateGoal {
    TermPredicateGoal(kind: #compound, term: term)
  }

  /// Tests whether recursive dereferencing leaves no unbound variables.
  @class
  isGround(_ term: Dynamic) -> TermPredicateGoal {
    TermPredicateGoal(kind: #ground, term: term)
  }

  /// Unifies argument with the selected one-based compound argument.
  @class
  arg(_ index: Dynamic, _ term: Dynamic, into argument: Dynamic) -> ArgGoal {
    ArgGoal(index: index, term: term, argument: argument)
  }

  /// Decomposes a term into functor and arity, or constructs a fresh compound.
  @class
  functor(_ term: Dynamic, _ functor: Dynamic, _ arity: Dynamic) -> FunctorGoal {
    FunctorGoal(term: term, functor: functor, arity: arity)
  }

  /// Relates a term to the logic list containing its functor and arguments.
  @class
  univ(_ term: Dynamic, into components: Dynamic) -> UnivGoal {
    UnivGoal(term: term, components: components)
  }

  /// Copies a term with fresh variables while preserving repeated-variable sharing.
  @class
  copyTerm(_ term: Dynamic, into copy: Dynamic) -> CopyTermGoal {
    CopyTermGoal(term: term, copy: copy)
  }

  /// Collects distinct unbound variables in first-occurrence order.
  @class
  termVariables(_ term: Dynamic, into variables: Dynamic) -> TermVariablesGoal {
    TermVariablesGoal(term: term, variables: variables)
  }
}

export (
  SucceedGoal,
  FailGoal,
  CutGoal,
  UnifyGoal,
  DisequalGoal,
  NegationGoal,
  OnceGoal,
  DisjunctionGoal,
  ArithmeticIsGoal,
  NumericComparisonGoal,
  TermComparisonGoal,
  CompareTermsGoal,
  TermPredicateGoal,
  ArgGoal,
  FunctorGoal,
  UnivGoal,
  CopyTermGoal,
  TermVariablesGoal,
  Goals,
)
