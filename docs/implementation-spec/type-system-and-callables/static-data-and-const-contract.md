# Static data and the `const` contract: implementation draft

**Status:** Draft  
**Implements:** [TDR-0098](../../decisions/accepted/0098-static-data-is-decided-per-value.md), [TDR-0100](../../decisions/accepted/0100-const-is-the-static-call-contract.md)  
**Normative owners:** [Static Evaluation §3, §13, §15–§20](../../spec/lang/typing/static-evaluation.md), [`type.data`](../../spec/lang/typing/type/type.data.md) (T0864–T0875), [`type.static-value`](../../spec/lang/typing/type/type.static-value.md) (T0260–T0264), [Source Declarations §1](../../spec/lang/objects/source-declarations.md), [`.telosc`](../../spec/compiler/telosc.md)

## 1. Current state

| Concern | Today | Location |
|---|---|---|
| Static values | `StaticValueData { Unit, Bool, Char, Int, Float, String, Symbol, Type(TypeId), StaticTerm(TypeId), Tuple, Sequence, Record, Data, Variant, Pack }` | [`telos-semantic/src/static_value/store.rs:263`](../../../telos-semantic/src/static_value/store.rs) |
| Static terms as types | `TypeData::ConstInt`, `TypeData::StaticData(AlgebraicStaticTerm)` | [`telos-semantic/src/types/store.rs`](../../../telos-semantic/src/types/store.rs) |
| Evaluator | `application.rs`, `machine.rs`, `pattern.rs`, `residual.rs`, `specialize.rs` | [`telos-semantic/src/static_eval/`](../../../telos-semantic/src/static_eval/) |
| `type data` | separate declaration category with static-only domains | [`type.data`](../../spec/lang/typing/type/type.data.md) (restated) |
| Native intrinsic identity | `NativeIntrinsicId` has three variants (`BoolAnd`, `BoolOr`, `BoolNot`) | [`telos-native-meta/src/primitive.rs:55`](../../../telos-native-meta/src/primitive.rs) |
| Static operation authorization | `StaticIntrinsicRegistry` keyed by exact `CallableId`; one operation (`NumberAdd`) | [`telos-semantic/src/static_intrinsic.rs:43`](../../../telos-semantic/src/static_intrinsic.rs) |
| Source-independent static IR | `CanonicalStaticProgram` over `OperationalNode` (constants, parameters, locals, binary/unary ops, static applications, constructions, `if`, blocks, `return`) | [`telos-semantic/src/static_definition.rs:82`](../../../telos-semantic/src/static_definition.rs), `:151` |
| Generic value arguments | only literals parse as value arguments (`is_value_generic_argument_ahead`); a call such as `cells(rows: R, columns: C)` does not parse there | [`telos-ast/src/parser.rs:2393`](../../../telos-ast/src/parser.rs) |
| Budget | `QueryBudget` counts steps, relation pairs, SCC iterations, type depth, residual nodes; no memory meter | [`telos-semantic/src/types/outcome.rs:61`](../../../telos-semantic/src/types/outcome.rs) |

Findings:

- `StaticValueData::Data` and `Variant` already exist, so per-value static data needs no new value form. It needs (a) eligibility of constructors and (b) removal of the parallel `StaticTerm`/`StaticData` path.
- Static evaluation already has frames, budgets, memo keys, and residual IR ([Static Evaluation §9–§10](../../spec/lang/typing/static-evaluation.md)). A static call is one more frame kind.

## 2. Per-value static data

1. Delete `StaticValueData::StaticTerm`, `TypeData::ConstInt`, and `TypeData::StaticData`. Migrate each producer:
   - an integer static argument becomes `StaticValueData::Int`;
   - a static data term becomes `StaticValueData::Data` or `Variant`;
   - singleton types use `exact(v)` over a `StaticValueId`.
2. A data constructor is static-eligible when it is the canonical compiler-derived constructor, or when it is a user constructor whose body passes the eligibility query (§3).
3. Universe and corpus `type data` declarations are rewritten to `data`, and associated `type data` to associated `data`. The owner and placement checks are reused unchanged.
4. Materialization: a static data value materializes as an ordinary immutable instance through the existing descriptor path. Nullary variants reuse the `DataSingleton` immediate tag.

## 3. The eligibility query

```text
static_eligible(callable) -> Eligibility { Eligible | Blocked(BlockingSite) }
```

- Memoized per stable callable identity in the incremental database.
- Computed by a syntactic and semantic walk of the checked body: every expression must be in the static subset ([Static Evaluation §15.1](../../spec/lang/typing/static-evaluation.md)); every call must resolve exactly (§15.2) to a callable that is itself eligible, or to a `const native`.
- Recursion: compute over strongly connected components of the static call graph, starting from "eligible" and removing members whose bodies block (greatest fixpoint).
- A declared `const` runs the query eagerly at the definition and reports `const.body-not-static` with the `BlockingSite`. An undeclared callable runs it lazily on first static use.
- The boundary check: when the caller's package differs from the callee's package and the callee is not declared `const`, report `static.callee-not-const`. Package identity comes from the module's `PackageInfo`.

`BlockingSite` carries the construct and the call chain, so diagnostics can render "`cells` → `helper` → `Clock.now` (not `const`)".

## 4. Static calls in the evaluator

- New frame kind `CallFrame { callable, receiver: Option<StaticValueId>, arguments, environment }`.
- Receiver resolution: static `data`/enum value → exact method lookup on the closed data type; static class value → exact lookup in the metaclass tower for that class value; module function → itself.
- Function arguments: a closure literal argument becomes an evaluator closure value (body plus captured evaluator environment). It may not escape the call; an escape check at return rejects closure-valued results (`static.escaping-closure`).
- `throw` → outcome `Invalid(StaticRaise { shape, static_arguments })`.
- Memo key: `(callable identity, canonical receiver and arguments, specialization environment)`. On a memo hit, the budget is charged the recorded cost of the original computation (SE-DETERMINISTIC-BUDGET).
- Budget: add a memory meter alongside the step meter. Charge it for big-integer limbs, pack and sequence elements, and string bytes.

## 5. `const native`

- Universe facades declare `const native` on each admitted operation. The facade loader verifies that each one's exact `CallableId` has an entry in the static evaluator's `const native` registry (the successor of `StaticIntrinsicRegistry`), and fails the Universe build otherwise. `NativeIntrinsicId` is not the key: it names runtime intrinsics only.
- Admitted set (CONST-AGREEMENT): `Int` arithmetic, comparison, and bitwise operations (arbitrary precision); `Float` `+ - * /`, `sqrt`, and comparisons (IEEE correctly rounded, no FMA contraction, canonical NaN); `String`/`Symbol`/`Bytes` byte-level operations; type-value construction and relations from the shared algebra.
- Excluded until a shared deterministic kernel exists: transcendental `Float` functions (`numerics.special.erf` and friends, `universe.math` `sin`/`exp`/`log`).
- Host natives are never called at compile time.

## 6. Static IR and fingerprints

- New `.telosc` section `STATIC_BODIES`: one entry per declared `const` callable, holding normalized semantic body IR over artifact-local ordinals qualified by the callable owner (the same ordinal discipline as semantic-world schema 3). It contains no raw syntax, evaluator frames, or VM values.
- The public API fingerprint includes each entry's content hash.
- Package-internal static IR for undeclared eligible callables lives in a section marked package-private. It is excluded from the public API fingerprint and loadable only by modules of the same package.
- Dependents record `(callable identity, body hash)` for each body their static results consumed. The loader rejects a mismatch, and the incremental database invalidates on body-hash change only.

## 7. Static calls in type positions

- An unreducible value-returning call becomes `Residual::Call { callable, arguments }`, interned with identity `(callable, canonical arguments)` (T0264). Substitution re-attempts reduction once arguments are closed.
- A `Type`-returning call in a type position must reduce. Otherwise report `static.type-call-not-reduced`, with a suggestion to use a `type` declaration.

## 8. Modifier parsing

`const` joins the declaration-modifier grammar in the evaluation slot (visibility, `const`, implementation, `primitive`). `const` on a class instance method is `const.no-static-receiver`. For a `const` class-side method, override checking adds `const.override-not-const`. The `const` binding form (`const x = e`) is unchanged; the parser distinguishes it by the following token (identifier versus `fn` or a member declaration).

## 9. Lint

`type.value-function`: a `type` declaration none of whose parameters or result is classified by a `TypeForm<_>`, and which is never used at type level (never passed as a kinded argument, never applied in a type position). The suggestion rewrites it to `const fn`.

## 10. Tests

- Eligibility: positive and negative cases for every row of the static subset; mutual recursion (eligible SCC, blocked SCC).
- Boundary: cross-package static call without `const` rejected; within package accepted; the fix-it inserts `const`.
- Agreement: property test that `const` calls on random static arguments equal runtime calls (Int, Float basic ops, String).
- Budget determinism: the same program cold, warm, and incremental produces identical `BudgetExceeded` diagnostics.
- Higher-order: `applyTwice` accepted; a non-static closure argument reports the call chain; a closure-returning call is rejected.
- Static raise: `throw ArgumentError.new("x")` in a static path renders constructor shape and message.
- Residuals: `Vector<Float, cells(rows: R, columns: C)>` in generic code; two identical residuals unify; one reduces after specialization.
