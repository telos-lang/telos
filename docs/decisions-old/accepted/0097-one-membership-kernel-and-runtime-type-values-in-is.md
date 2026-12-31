# TDR-0097 — One membership kernel; `is` accepts `Testable` runtime type values

- Proposed: 2026-10-30
- Ratified: 2026-10-30
- Status: Accepted
- Date: 2026-10-30
- Supersedes: none
- Amends: none (amends the specification rule in [Type Tests §31.3](../../spec/lang/typing/type-tests.md) that routed runtime-selected types to reflection)
- Depends on: [TDR-0054](./0054-class-declarations-join-the-binding-namespace.md), [TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md), [TDR-0096](./0096-types-are-lazily-reified-runtime-values.md)
- Related: [TDR-0027](./0027-error-handling-surface-syntax.md), [TDR-0032](./0032-amend-floor-admit-block-on-ensure.md) (handler matching now uses the kernel)
- Related specifications: [Type Tests](../../spec/lang/typing/type-tests.md), [Type Values](../../spec/lang/typing/type-values.md), [Runtime Typing Reflection](../../spec/lang/reflection/runtime-typing.md), [Static Evaluation](../../spec/lang/typing/static-evaluation.md)
- Implementation draft: [Membership kernel](../../implementation-spec/type-system-and-callables/membership-kernel.md)

## Context

`is` is compiler-owned semantic membership `v ∈ T`. It never dispatches a selector, and it
must be rejected when it cannot be implemented soundly
([Type Tests §1.1, §29](../../spec/lang/typing/type-tests.md)). The runtime kernel implements
only class ancestry (`value_in_class_ancestry` in
[`telos-core/src/typing/membership.rs`](../../../telos-core/src/typing/membership.rs)).
Exception `catch` matching still dispatches `is(_)` by selector, and a type selected at
runtime must go through the reflection API.

With types as values ([TDR-0096](./0096-types-are-lazily-reified-runtime-values.md)), that
leaves first-class types second-class exactly where they matter most. It also leaves
several membership surfaces that can disagree.

## Decision

### 1. One relation, one plan family, every surface

Membership is evaluated by one certified kernel: a `TypeTestPlan` interpreted by
`typing::membership`. Every surface consumes it:

| Surface | Refinement |
|---|---|
| `x is T`, `x is not T` with a static right side | positive and negative ([Type Tests §25](../../spec/lang/typing/type-tests.md)) |
| `x is t` with `t : Testable<B>` | positive branch: `B` |
| `match` type pattern `name is T` | binds `name : T` |
| `catch` / `on` handler type matching | binds the handler variable at the handler type |
| `t.admits(v)` | none (method call) |
| `TypingContext.matches(v, d)` | none; adds a capability check |
| static-evaluator `v is T` | static proof environment |

Plans are closed: `Top`, `Bottom`, class ancestry, exact case, type-form-of-kind, union,
intersection, product shape, exact value, and applied generic (only with retained
specialization evidence). A plan is interned with the type it tests.

### 2. A runtime right side must be `Testable<B>`

`x is t` with a runtime value `t` is well-formed only when `t` has static type
`Testable<B>`. The test is total and certified, preserving §1.1. The positive branch
refines `x` to `B`.

Common cases need no ceremony: `Meta(C) <: Testable<C>`, and a static type form `T` with a
runtime plan yields `exact(T) <: Testable<T>`. A value of plain type `Type` is not
testable; `t.testable` returns `Option<Testable<Any>>`.

### 3. Resolving the right side

Classes share the binding namespace ([TDR-0054](./0054-class-declarations-join-the-binding-namespace.md)),
so resolution is unambiguous:

- a right side that resolves to a static-evaluable expression is a static type form
  (DOM-EXACT);
- a right side that resolves to a runtime binding of `Testable` type is a runtime type
  value;
- anything else is `type-test.invalid-target`.

Runtime type values are accepted only as `is` right sides and in type patterns, never in
annotations (`let y: t` stays invalid).

Membership in an object-attached singleton class uses the same kernel as every
other class type value. No identity-special-case membership surface is
introduced. For singleton class `C` with canonical object `O`, acceptance of
`x is C` entails `x === O` only because TDR-0104 establishes that `O` is the
sole inhabitant of `C`.

### 4. Kind tests are type tests

`Type`, `AnyForm`, and `TypeForm<k>` are proper types, so `v is Type`, `List is
TypeForm<Type -> Type>`, and `Kind::Type is Kind` are ordinary type tests. A test that is
statically decided keeps the existing always-true and always-false warnings.

### 5. Static `is` is the subtype predicate on type values

In static evaluation, `v is T` runs over static values through the same prover and uses
the existing proof mapping: proof gives `true`, refutation gives `false`, and unknown
stays symbolic. `t is SubtypeOf<B>` is the same predicate as `Subtype<t, B>`.

### 6. Type patterns

`match` gains the pattern `name is T`. It reuses the type-test right-side grammar, avoids
colliding with `label: pattern` in record and labeled-pack patterns, and shares the
certified plans, pattern-space exhaustiveness, and reachability with `is`.

### 7. `catch` uses the kernel

Handler type matching uses the membership kernel. `Object.is(_)` keeps its ordinary method
meaning but is never consulted by `catch`. A user override of `is(_)` cannot change
handler selection.

### 8. Deliberately not added

- No `as` downcast: patterns plus refinement already give checked narrowing.
- `is!` stays retired; exact runtime class remains `value.class === C`.
- `in` never denotes a type test; the membership method is `admits`.

## Consequences

- Every membership answer in the language comes from one implementation, so static,
  runtime, reflective, and handler-matching answers cannot diverge.
- Type values become useful at the operator people reach for first, with flow
  refinement.
- [Type Tests §31.3](../../spec/lang/typing/type-tests.md) is replaced. §4.2 now admits
  `Type` as a proper target.
- `catch` handler matching changes from dispatch to kernel evaluation. Code that relied on
  overriding `is(_)` to steer handlers changes behavior; the Universe and corpus are
  migrated with the change.

## Rejected alternatives

### Keep `is` static-only (T1)

Rejected. Runtime types would be usable only through `t.admits(x)`, which gives no
refinement.

### Accept any `SubtypeOf<B>` and trap when evidence is missing (T2)

Rejected. A trapping `is` weakens the §1.1 totality rule, and common `List<Int>` values
would trap.

### An `as` operator

Rejected as a third spelling with a third failure model.
