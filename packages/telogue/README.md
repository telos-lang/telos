# Telogue

Telogue is a typed Prolog engine written in Telos. Declare predicates, add
facts and Horn rules, then ask for substitutions. Predicate arguments stay
in generic Packs; the resolver works on scoped terms.

Implementation is in progress. The sources pass parsing, but package
compilation and runtime conformance are blocked by compiler build errors.
See [implementation status](IMPLEMENTATION.md) for the current evidence.

## Facts, rules, and questions

```telos
from prolog import (Predicate, Variable, KnowledgeBase, Query, LogicEngine)

let parent = Predicate<*(Symbol, Symbol)>.named(#parent)
let grandparent = Predicate<*(Symbol, Symbol)>.named(#grandparent)

let x = Variable<Symbol>.named(#X)
let y = Variable<Symbol>.named(#Y)
let z = Variable<Symbol>.named(#Z)

let family = KnowledgeBase.of(
  parent(#alice, #bob),
  parent(#bob, #charlie),
  grandparent(x, z).when((
    parent(x, y),
    parent(y, z),
  ))
)

let who = Variable<Symbol>.named(#Who)
let question = Query.of(grandparent(#alice, who))
let answers = LogicEngine.new(family).solve(question).unwrap
System.print(answers.at(0).value(of: who))
```

The corresponding Prolog program is:

```prolog
parent(alice, bob).
parent(bob, charlie).
grandparent(X, Z) :- parent(X, Y), parent(Y, Z).

?- grandparent(alice, Who).
% Who = charlie.
```

A relationship is already a fact. `head.when((first, second))` constructs a
rule with an immutable Tuple body. A single-goal body needs a trailing comma:
`head.when((goal,))`. The explicit `Rule { head: ..., body: (...) }` form
remains available.

`Query.of(first, second)` is conjunction. Both clause order and goal order
matter: search is depth-first and left-to-right. An empty query succeeds once.

Reuse the same `Variable` value wherever a logical variable should be shared.
Calling `Variable.named(#X)` twice creates two different variables, even though
their labels match. `Variable<T>.anonymous` creates a fresh ignored variable.
Every rule invocation receives a fresh variable scope. Predicates also have
identity: two calls to `Predicate.named(#parent)` declare distinct predicates.

## Control and terms

```telos
let alternatives = Goals.either(
  Query.of(parent(#alice, who)),
  alternative: Query.of(parent(#bob, who))
)

let firstOnly = Goals.once(Query.of(alternatives))
let noParent = Goals.not(Query.of(parent(who, #alice)))
let same = Goals.unify(who, with: #charlie)

let point = Structure.named(#point, 1, 2)
let items = LogicList.of(1, 2, 3)
let tail = Variable<Dynamic>.named(#Tail)
let open = LogicList.cons(1, onto: tail)
```

`Goals.either` accepts queries directly. Its older List-based overload copies
the supplied containers. Nested queries are conjunction descriptions: their
variables use the enclosing invocation's scope when executed.

| Prolog operation | Telogue |
| --- | --- |
| `true`, `fail`, `!` | `Goals.succeed`, `Goals.fail`, `Goals.cut` |
| `X = Y` | `Goals.unify(x, with: y)` or `Goals.unify(x, y)` |
| `X \= Y` | `Goals.disequal(x, with: y)` |
| `\+ Goal`, `once(Goal)` | `Goals.not(query)`, `Goals.once(query)` |
| `X is Expr` | `Goals.is(x, expression)` with `ArithmeticExpr` |
| `var/1`, `nonvar/1`, `ground/1` | `Goals.isVariable`, `isNonVariable`, `isGround` |
| `atom/1`, `number/1`, `compound/1` | `Goals.isAtom`, `isNumber`, `isCompound` |
| `arg/3`, `functor/3`, `=../2` | `Goals.arg`, `Goals.functor`, `Goals.univ` |
| `copy_term/2`, `term_variables/2` | `Goals.copyTerm`, `Goals.termVariables` |
| `compare/3`, `@<`, `==` | `Goals.compare`, `Goals.termLess`, `Goals.termEqual` |

Unification includes an occurs check: cyclic terms fail. Disequality tests
whether the two terms can unify *now*; it does not install a delayed `dif/2`
constraint. Negation-as-failure discards trial bindings. Cut commits choices
inside its owning invocation; it leaves caller alternatives available.

Compounds render as `point(1, 2)`. Proper lists render as `[1, 2, 3]`, with
`[1 | Tail]` for open or improper tails. These strings are diagnostic displays,
not a quoted Prolog serialization format.

## Immutable values and explicit database updates

Queries, compound argument containers, control branches, pending goals, and
binding histories use immutable storage. `Query.goalList` returns a fresh
mutable List for interoperability. Changing it cannot change the query.
`Structure.fromList` also copies its input container.

```telos
let extended = family.withClause(parent(#charlie, #diana))
let preferred = family.withFirstClause(parent(#alice, #eve))
let saved = family.snapshot
```

These operations return independent database handles. Assertions, retractions,
and clearing on one handle leave the others' clause sequences unchanged.
For an explicitly changing database, use `assertFirst`, `assertLast`,
`retractFirst(where: ...)`, and `clear`. Engines observe subsequent changes to
the database handle they were given. A stream captures a database snapshot at
creation, so later assertions do not reorder its remaining answers.

Snapshots preserve containers and share their elements. Arbitrary mutable Telos
objects used as atom values remain mutable; use immutable values for logical
data whose meaning must stay fixed during search.

## Answers and limits

- `solve(query)` returns `Result<List<Solution>, LogicError>`.
- `solveFirst(query)` returns a fallible optional first answer.
- `proves(query)` returns a fallible Boolean.
- `stream(query)` provides `next` and bounded `collect(limit: ...)` operations.

`Solution.value(of: variable)` deeply reifies a binding. Unbound answers retain
scoped variable identity. Each solution keeps its own binding snapshot.

Use `SearchLimits.new(maxSteps: ..., maxDepth: ..., maxSolutions: ...)` with
the `limits:` overloads. Zero disables a budget. A solution limit ends normally;
step or depth exhaustion returns `LogicResourceError`. Arithmetic failures use
structured instantiation, type, domain, and arithmetic errors. Integer floor
division and modulo follow Telos; truncating remainder is a distinct operation.

Streams currently recompute bounded answer prefixes on each `next`. They
preserve answer order against their captured database, but do not retain a DFS
continuation. They do not make an infinite search fair or remove recursion.

## Implementation map

| Module | Responsibility |
| --- | --- |
| `predicate`, `variable`, `rule`, `query` | Typed program and question construction |
| `sequence`, `base` | Persistent sequences, clause storage, and explicit database updates |
| `scope`, `substitution`, `solution` | Scoped identities, unification, and reified answers |
| `term`, `control`, `arithmetic` | Logic data and built-in goal descriptions |
| `engine` | Public query facade and compatibility exports |
| `search`, `scheduling`, `search_limits` | Search state, ordered continuations, cut barriers, and budgets |
| `goals/` | Built-in execution grouped into arithmetic, comparison, construction, and copying |
| `evaluation/` | Numeric and term operations used by those handlers |
| `solution_stream` | Answer position and bounded-prefix replay against a snapshot |
| `term_order`, `errors` | Ordering and structured failures |

Execution follows `engine -> search -> goals -> evaluation`. Only `search`
recurses through proof alternatives and owns the step counter and cut barriers.
A built-in handler returns a branch outcome; the scheduler decides whether to
resume the remaining conjunction. Evaluation helpers never call the scheduler.
This keeps the import graph acyclic.

Each nominal type and its inherent methods stay in their owning module, as
required by Telos. `prolog.engine` still exports `LogicEngine`, `Substitution`,
`Solution`, `SearchLimits`, `SolutionStream`, and the scoped term/variable types,
so existing imports continue to refer to the moved declarations.

Sequence prepend/tail and binding-history forks share existing nodes. Sequence
indexing, binding lookup, and appending a clause take linear time. There is no
predicate index yet. Temporary Lists remain useful for collecting output.

Deferred features include meta-call, catch/throw, aggregation, clause
introspection, indexing, delayed constraints, and a Prolog source parser.
`Rational` and `Complex` arithmetic are also outside the current dialect.

## Running the examples and conformance fixtures

From the repository root, once the compiler builds:

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' cargo run -p telos-cli --bin telos -- dev run packages/telogue
RUSTFLAGS='' RUSTC_WRAPPER='' cargo run -p telos-cli --bin telos -- dev run packages/telogue/tests/runtime
```

The runtime fixture includes resolution, recursion, occurs checks, control,
arithmetic, ordering, term construction, streams, and immutable-container
regressions. Its presence does not establish that those tests have passed.
