# Static Evaluation

> **Migration scope:** existing semantic contract retained; not a fresh implementation certification. Newer accepted product, callable, type-form, reflection and diagnostic owners take precedence where their contracts overlap.

**Status:** Normative  
**Semantic ownership:** compile-time constants, executable static `type` definitions,
static values, control flow, proof predicates, static calls and the `const` contract,
static eligibility, recursion, residualization, budgets, materialization, and
cross-module static semantics.

**Decisions:** [TDR-0090](../../../decisions/accepted/0090-structural-static-evaluation-packs-products-sums-and-binding-semantics.md),
[TDR-0098](../../../decisions/accepted/0098-static-data-is-decided-per-value.md),
[TDR-0100](../../../decisions/accepted/0100-const-is-the-static-call-contract.md),
[TDR-0106](../../../decisions/accepted/0106-proof-predicates-are-proof-refining-conditions.md).

## 1. Core law

Static evaluation is an alternate semantic evaluation strategy for a defined subset of
ordinary Telos constructs.

It is not bytecode execution, a compile-time VM, arbitrary runtime method dispatch, or
arbitrary native execution. It may run Telos-bodied callables whose bodies are
static-eligible (§15), resolved exactly, and `const native` operations with a registered
static implementation; nothing else executes.

## 2. Static contexts

A constant binding evaluates its initializer statically:

```telos
const x = expression
```

Parameterized `type` declarations define reusable static computation:

```telos
type Optional<T> =
    T | None

type IsSubtype<A: Type, B: Type>: Bool =
    Subtype<A, B>

type Count<*P>: Int {
    let mut count = 0
    for _ in P {
        count += 1
    }
    count
}
```

Expression bodies use `=`. Block bodies do not.

The default result domain of a `type` declaration is `Type`; explicit static result
domains such as `Bool`, `Int`, `ProductShape`, or `Variants` are permitted when
defined by the type/static-domain system.

Static calls to module functions and methods are governed by the `const` contract (§15).
A `type` declaration is a kinded type-level function; a `const fn` is a value-level
callable (§19).

## 3. Static values

Static evaluation may produce immutable semantic values including:

```text
Unit
Bool
Int
Float
String
Symbol
Type and other type values (TypeForm<K>)
Kind, Parameter, BinderMode, Boundary, TypeShape, and Argument values
Tuple
Record
data and Sum values built from static-eligible constructors with static arguments
closed homogeneous Array and Vector sequence values
```

A data construction is static exactly when its constructor is static-eligible and every
argument is static ([TDR-0098](../../../decisions/accepted/0098-static-data-is-decided-per-value.md)).
Identity-bearing values (class instances, mutable collections, escaping closures) are
never static values.

When a static context requires a data construction to reduce and its constructor is
ineligible or an argument is not static, the diagnostic is
`static.non-static-construction`. Symbolic evaluation follows the outcome rules in §6.

Static values are semantic values, not VM objects. They never depend on runtime heap
identity, arena offsets, or process-local symbol IDs.

Static `Array<T>` and `Vector<T, N>` values contain ordered, finite element values
and retain their checked ordinary result type. Static Array values materialize as
frozen runtime Arrays; static Vector values materialize as immutable Vectors. The
source-level family selection and literal defaults are specified by
[Sequence Literals](../collection/sequence-literals.md).

A closed static Vector sequence requires an exact extent equal to its produced
element count. When a Vector identity spread still has a symbolic extent,
evaluation returns `Symbolic`; it does not publish a closed sequence value. The
evaluator may reduce the construction once that extent is a closed exact static
integer. It does not invent symbolic extent arithmetic or perform generic type
substitution to force closure.

Reduced structural static values form an acyclic DAG. Recursive semantic entities are
represented by stable semantic references rather than recursively expanded values.

## 4. Allowed control and expressions

Subject to static eligibility, static evaluation supports ordinary Telos forms including:

- literals and static references;
- deterministic arithmetic, comparison, boolean operations, and semantic equality;
- construction and projection of static Tuple, Record, data, and Sum values (proper `Pack` retired per TDR-0111);
- construction of closed homogeneous Array and Vector sequence values;
- `if`;
- `match`;
- `for`;
- `while`;
- local `let`;
- local `let mut`;
- assignment to evaluator-local mutable slots;
- `return`, `break`, and `continue`;
- destructuring and structural reflection;
- parameterized and recursive `type` application;
- compiler relation/proof predicates;
- proof-refining conditional branches (§7.1);
- static `is`, `is not`, and `match` type patterns ([Type Tests](type-tests.md));
- reflective accessors on static type values (`kind`, `shape`, `constructor`) and type-value
  construction (`|`, `&`, application);
- static calls to static-eligible callables (§15);
- non-escaping closure literals passed as arguments to static calls (§17).

Untaken branches are not evaluated.

### 4.1 `while`

`while` is an explicit semantic control-flow construct.

The static evaluator directly evaluates canonical `while` semantics. A selector,
method, protocol, or user declaration named `whileTrue` has no intrinsic or privileged
meaning in static evaluation.

Runtime lowering may independently compile semantic `while` into efficient control
flow after semantic analysis.

## 5. Forbidden effects

Static evaluation executes only the static calls admitted by §15 and cannot observe:

- I/O, filesystem, network, or process state;
- clock or randomness;
- runtime mutable global state;
- runtime object identity;
- fibers, scheduler, threads, or similar execution state;
- natives other than `const native` operations;
- module runtime bindings (`let`, `let mut`) or class instances.

Unsupported runtime behavior in an untaken branch does not invalidate a computation
whose selected branch is otherwise statically valid.

## 6. Evaluation outcomes

The semantic evaluator distinguishes at least:

```text
Reduced(value)
Symbolic(residual)
Invalid(error)
Recursive(cycle)
BudgetExceeded(report)
Cancelled
```

A closed `const` must finish `Reduced`.

An open/generic static definition may remain `Symbolic`.

## 7. Proof predicates

`Equivalent`, `Subtype`, and `Conforms` have public static result domain `Bool`.

Internally:

```text
proof       -> true
refutation  -> false
unknown     -> symbolic residual
blocked     -> preserved blocked/residual state as appropriate
dynamic     -> symbolic only where the static context permits it
```

Failure to prove is never converted to `false`.

In an open generic definition, an unresolved predicate remains part of normalized
semantic residual computation. Tooling may report that the expression is unresolved
until specialization.

A context requiring a concrete closed result diagnoses failure to determine the Bool
rather than choosing a branch arbitrarily.

### 7.1 Proof-refining conditions

The compiler-owned predicates `Conforms`, `Equivalent`, and `Subtype` can refine
type evidence in a condition, subject to
[TDR-0106](../../../decisions/accepted/0106-proof-predicates-are-proof-refining-conditions.md).
`Conforms<A, Trait>` refines only when `Trait` resolves to a nominal trait with a
trait surface. Structural classifiers such as `Product`, `OrderedProduct`,
`UnorderedProduct`, and `Sum` remain Boolean predicates but do not refine in
this version.

Refinement applies only to the direct compiler-owned predicate and the
syntactic condition forms in the table below. A user `type` alias that wraps a
predicate, a `let`-bound predicate result, runtime equality between type
values, and Boolean-valued `const fn` calls remain opaque. `is` and `is not`
continue to establish value refinements under
[Type Tests](type-tests.md); they do not establish generic
conformance, equivalence, or subtype evidence.

| Condition | Then-region proof facts | Else-region proof facts |
|---|---|---|
| `P`, a proof predicate | The positive goal of `P` is assumed | The negated goal of `P` is recorded for reachability only |
| `not C` | The false facts of `C` | The true facts of `C` |
| `C1 and C2` | The union of true facts from `C1` and `C2`; `C2` is checked under the true facts of `C1` | None |
| `C1 or C2` | None in this version | The union of false facts from `C1` and `C2`, for reachability only |
| Any other Boolean expression | None | None |

Parentheses do not change condition shape. An opaque Boolean expression may
appear within `and` or `or` and contributes no proof facts. Value-refinement
facts from type tests compose according to their own rules; this table governs
only type-relation evidence. In `C1 or C2`, check `C2` under the false facts of
`C1`; those facts may prune paths but cannot justify a type operation.

Positive facts are available in `if` regions and the body of `while P` while
`P` holds. Negative facts are for pruning only. Earlier false facts in an
`else if` chain remain useful for reachability but never justify a type
operation. At a control-flow join, retain only facts shared by every reachable
predecessor; an unreachable predecessor contributes no facts. Thus a positive
fact survives an early exit such as `if not P { return }` when the only
reachable continuation proves `P`. Only negative facts from the condition may
remain after a loop. Facts do not cross function boundaries. A non-escaping closure
created within a refined static region may use that region's facts.

Within a positive region, the proven goal acts as an assumed generic
obligation. It may justify operations such as forming a trait-qualified
associated projection. It creates no conformance identity or coherence
participation and no runtime evidence slot.

In runtime-lowered code, a refining predicate whose subject is open is an
error (`proof.refinement.open_runtime_condition`). A subject is open when a
relevant predicate operand contains an unresolved generic type parameter.
Predicates over closed exact types are decided statically, and the selected
branch is checked under the proven facts. The static evaluator enters a
refined branch only when the predicate is proven. An open condition remains
symbolic and selects neither branch until specialization. When a closed static
context requires a concrete result, `Unknown`, `Blocked`, or `Dynamic` selects
neither branch and remains an invalid static outcome. In particular,
`Conforms<Dynamic, Trait>` never refines.

Branch-local evidence must not escape. The type of the conditional expression,
bindings visible after the join, and the declared result type must be
well-formed under the joined facts. Otherwise the compiler reports
`proof.refinement.escape`. A type-level computation may return a type value
formed inside the proven region; that value is not itself an escape.

## 8. Patterns and structural control

Static and runtime matching use one Telos pattern language and one semantic pattern
resolver. Static evaluation consumes the same resolved variant candidates, projections,
exhaustiveness/usefulness results, and branch proof environments used by ordinary
matching.

C4 adds only the structural pattern forms required to express product tails and
captures (with internal pack lanes where applicable); it does not define a separate static pattern language.

Static structural `for` does not invoke the runtime iterator protocol. It iterates
canonical structural entries directly.

For heterogeneous structural subjects, the body is evaluated with per-iteration exact
refinement while remaining valid across all reachable iterations.

Anonymous open tails describe possible structure and are not finite iterations.

## 9. Recursion and residualization

Static recursion uses explicit evaluator frames, not unbounded host-language recursion.

The memo/cycle key is:

```text
stable static-definition or callable identity
+ canonical static arguments (receiver included)
+ relevant specialization/proof environment
```

Static calls may be memoized by that key. Memoization never changes outcomes (§10).

Exact repetition of an in-progress key is a cycle. Changing-argument recursion is
permitted until it reaches a base case or budget.

Unresolved generic computation is represented by normalized semantic residual IR.
Residuals are not raw source AST and not suspended evaluator stacks.

Residual identity includes the proof facts that affect branch evaluation. An
open proof condition remains residual and is reevaluated after specialization;
the evaluator must not choose a branch from a condition that is still
unresolved.

## 10. Budgets and cancellation

Static evaluation uses the compiler's resource and cancellation authorities. A dedicated
static-execution meter bounds guest computation, semantic memory, call depth, and residual
growth. Type relations, proof queries, and other semantic suboperations retain their own
query budgets. Nested static calls and applications share the root execution meter.

Execution fuel measures canonical guest operations, including loops, calls, patterns,
construction, and size-dependent native work. Evaluator scheduling and diagnostic trace
bookkeeping do not consume guest fuel. Work remains cooperatively cancellable, including
operations that consume no guest fuel.

Budget and cancellation terminal states are not silently converted into valid semantic
results.

The static meter counts memory as well as fuel, because arbitrary-precision integers and
large packs are legal static values. A memoized result is charged as if it had been
computed, including its relative call-depth requirement. Cache and interning state never
change whether a computation exceeds its budget, and cold and incremental builds agree.
Compile-time execution of dependency code remains subject to these resource bounds.

Memory charges derive from semantic value shape, including integer limbs, string bytes,
and collection elements. They do not depend on host allocator behavior.

## 11. Reflection recursion safety

Reflection describes immediate structure only.

If a product field contains a recursive type, reflection stores the contained `Type`
value/reference; it does not recursively expand that type's `ProductShape`.

Likewise, constructing a Tuple/ProductShape/Variant value does not implicitly reflect
its own type.

Capability derivation and reflection originate from lower-level canonical declaration
facts; neither recursively proves the other.

## 12. Constant materialization

A reduced static value may be consumed at runtime through a semantic materialization
descriptor.

```text
source initializer
    -> semantic static evaluation
    -> StaticValue
    -> materialization descriptor
    -> runtime lowering/materialization
```

The initializer is never rerun at runtime.

Materialization may choose immediate constants, shared immutable objects, flat products,
or other physical representations without changing semantic value identity.

## 13. Cross-module semantics

Exported constants include stable value identity/content in dependency fingerprints.

Exported reusable static definitions expose checked semantic definition information and
stable normalized residual semantics only as needed for specialization. Metadata never
serializes evaluator frames, AST pointers, VM object references, or session-local IDs.

A declared `const` callable publishes its checked body as static IR in its artifact, and
the body's hash is an input of the public API fingerprint. Static calls between modules of
one package use a static-code section internal to the package, which is not public API.
A dependent records which published bodies its static results consumed, so it is
invalidated only when one of those bodies changes
([`.telosc`](../../compiler/telosc.md)).

Cold and incremental evaluation must agree.


## 14. Computed Record keys and static formation cycles

A computed Record key is written as `[expression]`. Its expression is checked
with ordinary Telos name and binding semantics, then evaluated only when it is
statically eligible under this specification. Runtime bindings and arbitrary
runtime effects do not become static merely because they appear in a key.

A computed key required to form a closed Record type or a resolved structural
pattern must reduce to one concrete key in the Record key domain: `String`,
`Symbol`, `Int`, or `Bool`. The reduced semantic value determines the key's
identity. In particular, a Symbol key and a String key with the same printed
text are distinct. Duplicate detection occurs after reduction and uses
canonical Record-key identity. A symbolic result is not a concrete key and may
remain deferred only in a context whose language rules explicitly permit
symbolic structural residualization; it must not be treated as a closed key.

Static constants may be used by computed keys through their checked static
values. Forming a constant's declared type may itself require computed keys and
other constants; these dependencies are demand-driven and recursively checked.
There is no source-order rule requiring all constants to be evaluated before all
types, or all types before all constants.

A static formation cycle is invalid when forming a closed static constant's
declared type requires a computed Record key whose static evaluation directly
or transitively requires that same constant. Such a dependency cycle has no
fixed-point meaning. It must not be resolved by source order, initializer-first
speculation, a guessed value, a symbolic key placeholder, or a value retained
from an earlier successful analysis. The cycle produces a deterministic
invalid/recursive semantic result with a diagnostic; it must not hang or publish
a concrete Record type based on stale information.

Cold analysis and incremental analysis of the same source must agree on reduced
keys, resulting Record types, diagnostics, and downstream semantic results.

## 15. Static calls and the `const` contract

### 15.1 Static eligibility

A callable is **static-eligible** when its body is in the static subset on every path:
§4's forms, calls to static-eligible callables, non-escaping closure literals, and static
`is` and type patterns. A path that ends in `throw` is allowed (§18). The subset excludes
class instantiation, field mutation, escaping closures, capture of `let mut` by a closure,
sends on `Dynamic`, dispatch that cannot be resolved exactly, natives that are not
`const native`, `try`/`catch`, fibers and `yield`/`await`, and reads of module runtime
bindings.

### 15.2 Exact resolution

A call is a static call only when its target resolves statically and exactly:

| Receiver | Resolution |
|---|---|
| module function | the function itself (bound statically, [Module Functions](../callables/functions.md)) |
| static `data` or enum value | the data type is closed and final, so the method is exact |
| static class value (class-side method) | exact in the metaclass tower for that class value |
| symbolic receiver in generic code | residual until specialization, then resolved exactly |
| class instance, `Dynamic` | never static |

Static lowering consumes the exact checked semantic target, specialization, and proof
evidence produced by ordinary checking. It does not repeat dispatch, generic inference, or
associated normalization. Only a proven `NotApplicable` removes a conditional or trait
candidate from consideration. `Unknown`, `Blocked`, `Dynamic`, `Cancelled`,
`BudgetExceeded`, and `InternalFailure` are unresolved, not absent: they never become a
missing candidate and never silently become dynamic dispatch.

### 15.3 Inferred within a package, declared across packages

An undeclared callable's eligibility is inferred lazily on its first static use and
memoized by stable callable identity. Mutual recursion takes the greatest fixpoint over the
strongly connected component of the static call graph.

A static call whose callee belongs to another package requires the callee to be declared
`const`. Otherwise the call is `static.callee-not-const`, with a fix-it that adds `const`
when the callee is editable. Inside one package, inference applies across modules.

A foreign public `const` body may depend on non-public or inferred-static implementation
helpers. Their executable bodies may be transported as artifact implementation dependencies
without granting source visibility or external entry authority
([Telosc: Static bodies](../../compiler/telosc.md)). Such a helper is executable only as
the target of an authorized static call edge; the artifact does not make it source-visible or
directly callable.

### 15.4 Declared `const`

`const` is a declaration modifier in the evaluation slot (visibility, `const`,
implementation, `primitive`; [Source Declarations §1](../objects/source-declarations.md)). A declared
`const` body is checked at the definition against §15.1; a failure is
`const.body-not-static`, naming the blocking construct.

| Target | Rule |
|---|---|
| module function | `const fn` |
| instance method of `data` or an enum | legal |
| class-side method (`const Self.name`) | legal; an override of a `const` class-side method must be `const` (`const.override-not-const`) |
| instance method of a class | `const.no-static-receiver` |
| trait requirement | deferred |
| `native` method or function | `const native`, Universe only, with a registered static implementation (§16) |

For module functions, `native` describes runtime implementation provenance and `const`
describes the static-call contract. `const native fn` therefore requires both a canonical
runtime native implementation and a registered static implementation that satisfies
`SE-CONST-AGREEMENT`. A `native fn` without `const` is not statically callable merely
because its runtime implementation is native.

```telos
data Layout { RowMajor  ColumnMajor }

impl Layout {
    const stride(rows: Int, columns: Int) -> Int {
        match self {
            Layout::RowMajor => columns
            Layout::ColumnMajor => rows
        }
    }
}

const fn cells(rows: Int, columns: Int) -> Int { rows * columns }

const total = cells(rows: 16, columns: 4)      // static: 64
```

### 15.5 Runtime calls

A `const` callable is an ordinary runtime callable. A runtime call whose arguments are
static may be folded only as an unobservable optimization; the result remains a runtime
value (T0259). `const x = f(…)` demands a static result.

## 16. Compile-time and runtime agreement

If a `const` call reduces statically to `v`, the same call at runtime returns a value
static-equivalent to `v` (CONST-AGREEMENT, T0262).

`const native` is therefore admitted only for operations with bit-exact specified
semantics:

- arbitrary-precision `Int` operations;
- correctly rounded IEEE `Float` operations (`+`, `-`, `*`, `/`, `sqrt`, comparisons),
  with no fused-multiply-add contraction and no observable NaN payloads;
- byte-level `String`, `Symbol`, and `Bytes` operations;
- type-value construction and relations from the shared type algebra.

A transcendental `Float` function is `const native` only when one implementation is used
by both the static evaluator and the runtime. Host natives are never executed at compile
time.

## 17. Function arguments

A static-eligible callable may call its function-typed parameters. In a static call, each
function argument must be a non-escaping closure literal or an `&` reference to a
static-eligible callable. It is evaluated where it is applied. An argument that cannot run
statically ends the evaluation as `Invalid`, and the diagnostic shows the call chain.
Returning a closure from a static call is forbidden.

```telos
const fn applyTwice(_ transform: (Int) -> Int, _ value: Int) -> Int {
    transform(transform(value))
}

const a = applyTwice(|n| n * 3, 2)            // static: 18
```

## 18. Static raise

Reaching `throw e` during static evaluation ends the computation with outcome
`Invalid(StaticRaise)`. The error value is not constructed. The diagnostic renders the
raised constructor's shape and any arguments that are static values.

## 19. Static calls in type positions; `type` versus `const fn`

A static call may appear where a static expression is admitted, including generic
arguments:

```telos
class Grid<R: Int, C: Int> {
    cellsBuffer -> Vector<Float, cells(rows: R, columns: C)> { … }
}
```

Generic value arguments admit qualified data constructor calls, unqualified static calls,
and parenthesized static expressions. A bare qualified path is elaborated against its
parameter classifier: a `TypeForm<_>` classifier selects the exact-case type; a value
classifier selects the static value. The spelling of the path does not choose the meaning.

- A call returning a value that cannot reduce because its arguments are symbolic is an
  **opaque residual** identified by its callee and canonical arguments (T0264). It is
  unfolded only once its arguments are concrete; it is never unfolded symbolically.
- A call returning `Type` in a type position must reduce fully. Generic code that needs a
  computed type over symbolic arguments uses a `type` declaration.

A `type` declaration is a kinded type-level function: applied with `<>`, valid as a kinded
argument such as `Map<F>`, and normalized as a type term. A `const fn` is a value-level
callable with no kind: applied with `()`, also callable at runtime, and not a valid
argument for a `TypeForm<…>` parameter. A `type` body may call `const fn`. The lint
`type.value-function` suggests `const fn` for a `type` none of whose parameters or result
is classified by a `TypeForm<_>`, and which is never used at type level.

## 20. Invariants

| Invariant | Rule |
|---|---|
| **SE-RESOLVED-CALL** | A static call requires exact static resolution and a static-eligible target. |
| **SE-CONST-BOUNDARY** | A static call into another package requires a declared `const` callee. |
| **SE-CONST-AGREEMENT** | Static and runtime results of a `const` call agree. |
| **SE-NO-HOST-NATIVES** | Only `const native` operations with a registered static implementation run at compile time. |
| **SE-DETERMINISTIC-BUDGET** | Memoization and cache state never change outcomes or budget results. |
| **SE-OPAQUE-RESIDUAL** | Unreduced value-returning calls in type positions are opaque residuals; `Type`-returning ones must reduce. |

## 21. Diagnostics

| Code | Condition |
|---|---|
| `static.non-static-construction` | A required static data construction has an ineligible constructor or non-static argument. |
| `static.callee-not-const` | A static call crosses a package boundary to a callable not declared `const`. |
| `static.escaping-closure` | A closure escapes static evaluation. |
| `static.type-call-not-reduced` | A call returning `Type` in a type position cannot reduce fully. |
| `const.body-not-static` | A declared `const` body contains a construct outside the static subset. |
| `const.no-static-receiver` | A class instance method is declared `const`. |
| `const.override-not-const` | An override of a `const` class-side method is not `const`. |
| `proof.refinement.escape` | Error: a branch-local proof is needed to form a conditional result, post-join binding, or declared result type. |
| `proof.refinement.open_runtime_condition` | Error: an open proof-refining condition appears in a runtime-lowered body. |
| `proof.refinement.non_refining_alias` | Lint: a `let`-bound or user-type-aliased predicate is later used where its evidence would be needed. |
| `proof.condition.unreachable_branch` | Warning: a closed predicate is refuted or the branch facts are contradictory. |

When a projection cannot be formed for lack of evidence, its diagnostic should
suggest a matching `where` constraint or a direct `if Conforms<...>` condition.
It must distinguish missing evidence from a refuted conformance.
