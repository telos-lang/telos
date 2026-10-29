//! Public Telogue exports for typed logic programs and queries.
//! The package exposes a Telos API; it does not parse Prolog source text.

expose .id
expose .variable
expose .term
expose .goal
expose .clause
expose .predicate
expose .relationship
expose .rule
expose .query
expose .base
expose .engine
expose .scope
expose .substitution
expose .solution
expose .scheduling
expose .search_limits
expose .search
expose .solution_stream
expose .evaluation
expose .goals
expose .control
expose .errors
expose .arithmetic
expose .term_order
expose .sequence

export (
  VariableId,
  PredicateId,
  VariableScopeId,
) from .id

export Variable from .variable
export (Term, Structure, LogicList, ResolvedStructure) from .term
export Goal from .goal
export Clause from .clause
export Predicate from .predicate
export Relationship from .relationship
export Rule from .rule
export Query from .query
export KnowledgeBase from .base
export (Substitution, Solution, SearchLimits, SolutionStream, LogicEngine) from .engine
export (
  LogicError,
  LogicInstantiationError,
  LogicTypeError,
  LogicDomainError,
  LogicArithmeticError,
  LogicResourceError,
) from .errors

export ArithmeticExpr from .arithmetic
export TermOrder from .term_order
export LogicSequence from .sequence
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
) from .control
