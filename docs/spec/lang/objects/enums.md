# Telos Language Specification — Runtime Closed Sums and Cases

## Compatibility status

The canonical runtime algebraic declaration form is `data`. A `data`
declaration may define either a product or a closed sum. A sum-shaped `data`
declaration owns its cases and exact-case semantics. The spelling `enum` is an
ordinary identifier and is not a Telos declaration keyword. This document
owns closed-sum runtime behavior; it does not define a second algebraic declaration
category. The cross-specification sum/variant model is summarized by [Sums and variants](../product/sums-and-variants.md). Sum classification and viewer-scoped root/variant structural reflection are owned by [Structural reflection](../reflection/structural.md).

Sum cases are declared directly inside a sum-shaped `data` declaration.
`@variant` is retired: it is unsupported inside `data` bodies and inside class
bodies, including sealed classes.

In this document, **closed sum** names the language semantic category and its
root type. Remaining uses of *enum* in descriptive terms such as *enum root*
refer to the corresponding runtime/semantic concept, not to source syntax or
a distinct declaration category. The filename is retained for stable links.

## Overview

A `data` declaration with a sum body introduces a **nominal closed sum type**. The declaration defines the complete set of cases that constitute the sum. Each case has its own semantic identity and may carry a payload whose components form that case's product state.

```telos
data Expression {
  Literal(_ value: Int)
  Add(_ left: Expression, _ right: Expression)
}
```

`Expression` is the closed-sum root type. `Expression::Literal(_)` and `Expression::Add(_, _)` identify distinct cases and induce distinct exact-case semantics.

A sum-shaped `data` declaration owns three related but distinct things:

- common **structural requirements** that every applicable exact case must witness;
- the complete closed set of variants;
- common root behavior/closed-case behavioral contracts.

Each variant owns its own complete concrete structural state and may attach
behavior-only exact-case declarations.

```telos
data Expression {
  span: SourceSpan

  Literal(
    _ value: Int,
    span: SourceSpan,
  ) {
    evaluate -> Int = value
  }

  Add(
    _ left: Expression,
    _ right: Expression,
    _ span: SourceSpan,
  ) {
    evaluate -> Int = left.evaluate + right.evaluate
  }

  evaluate -> Int
  precedence -> Int = 100
}
```

The same root and exact-case behavior may instead be organized through inherent
`impl` declarations. Inline bodies and `impl` share the same semantic owners and
coherence domains.

> **Core invariant**
>
> A sum-shaped `data` declaration is a nominal closed sum. The root owns common
> contracts and the closed case set; each exact case owns all concrete instance
> state. Root contracts, case structural components, case identity, behavior
> identity, and physical representation are distinct concepts.

---

# Semantic Category

## Sum-shaped `data` declarations

A sum-shaped **data declaration** introduces a nominal closed-sum type and its complete set of cases.

```telos
data Result<T, E> {
  Ok(_ value: T)
  Error(_ error: E)
}
```

The declaration establishes:

- the nominal identity of `Result`;
- the data type's generic parameters;
- any common root structural requirements;
- the closed set of cases;
- the payload shape of each case;
- any case-local generic parameters;
- any case-specific result specialization permitted by the type system;
- any root behavioral requirements/defaults declared inline.

A sum body is phase-ordered:

```text
root structural requirements
    then
variants
    then
root behavior
```

A component-shaped declaration after the first variant is invalid. A variant after
root behavior has begun is invalid. Attached variant bodies are behavior-only and
cannot add state.

The full parser/classifier rule for distinguishing product and sum bodies is
authoritative in [Sums and exact-variant products](../product/sums-and-variants.md).

## Root structural requirements

A component-shaped declaration before the first variant becomes a **root structural
requirement** when whole-body classification determines that the declaration is a
sum:

```telos
data Event {
  source: Source

  Created(
    _ entity: Entity,
    source: Source,
  )

  Deleted(
    _ source: Source,
    _ id: EntityId,
  )
}
```

The root `source: Source` declaration is not storage. It promises that every
applicable exact case has a compatible projected structural component named
`source`.

A root structural requirement:

- creates no root logical slot;
- creates no root `DataComponentId`;
- creates no constructor argument/default;
- may state projection visibility plus name and type;
- may not use positional addressing, a slot-shaped binding, `via`, `mut`, or an
  initializer/default.

Each exact-case witness remains a distinct case-local structural component.

A structural requirement is satisfied only by a projected structural component.
An arbitrary getter/method cannot witness it, and a slot-only component cannot
witness it because it has no projection.

After exact-case specialization, the witness projection must be member-compatible
with the root requirement and at least as accessible:

```text
viewers(root structural requirement)
    subset-of
viewers(exact-case structural witness)
```

A more broadly visible exact-case witness does not widen the root contract.

A satisfied root structural requirement may be projected from a root-typed receiver;
semantically the projection is routed to the receiver's exact-case structural
witness. This does not make the sum root a Product and does not create shared root
storage.

## Closed-sum root type

The type introduced by the sum-shaped data declaration is the **closed-sum root type**.

For:

```telos
data Option<T> {
  Some(_ value: T)
  None
}
```

`Option<T>` is the closed-sum root type.

The root type denotes values that may belong to any variant allowed by the exact applied enum type.

A root-typed value is not assumed to belong to a particular variant unless semantic analysis, construction, or control-flow refinement proves an exact case.

## Variants

A **variant** is one alternative of an enum's closed sum.

For:

```telos
data Result<T, E> {
  Ok(_ value: T)
  Error(_ error: E)
}
```

`Ok` and `Error` are distinct variants.

A variant has stable semantic identity independent of:

- the shape of its payload;
- its runtime tag encoding;
- its physical payload layout;
- the callable object used to construct it;
- any reflected descriptor used to inspect it.

Two variants remain distinct even when they carry payloads of identical type and shape.

```telos
data Token {
  Identifier(_ text: String)
  Keyword(_ text: String)
}
```

`Token::Identifier(_)` and `Token::Keyword(_)` are different variants despite carrying the same payload type.

> **Variant identity invariant**
>
> Variant identity is semantic. Equal payload layout does not imply equal variant identity.

## Exact-case types

A variant induces an **exact-case type**: a type-state in which the receiver is known to belong to one specific variant of the enum.

Conceptually, the distinction is:

```text
Expression
    enum root type

Expression::Literal(_)
    exact case

Expression::Add(_, _)
    exact case
```

Exact-case types participate in:

- variant payload access;
- case-specific behavior lookup;
- pattern-matching refinement;
- GADT result specialization;
- variant-local generic reasoning;
- case-specific conformance or behavior where separately permitted.

An exact-case type is not a separate nominal declaration unrelated to the enum. It is the exact variant-specific type state of the enum value.

> **Exact-case guarantee**
>
> When the type system proves an exact case, case-specific type information and behavior become available without promoting those members to the enum root.

### Formal exact-case type rules

Exact-case types are first-class proper types (`kind == Type`).

1. **Source syntax:** Exact-case type annotations require the exact selector shape matching `impl` targets:
   - Nullary singleton: `EnumType::Variant` (for example `Option<Int>::None`)
   - Zero-argument constructor: `EnumType::Variant()`
   - Payload constructor: `EnumType::Variant(_, label: _)` (for example `Option<Int>::Some(_)`, `Secret::Item(_, secret: _)`)
   Omitting `(...)` for a payload-carrying variant (such as `Option<Int>::Some`) is a static error.
2. **Well-formedness:** `E::V` is well-formed iff:
   - `E` is a proper type (`kind(E) == Type`) whose nominal origin is a closed-sum `data` declaration `D` (inference holes `_` are permitted in hole-admitting positions such as `let x: Option<_>::Some(_) = Some(15)`); omitting owner type arguments (such as `Option::None` in type position) is a kind error;
   - `V` resolves by exact selector shape to a declared variant of `D`;
   - no variant-local generic arguments are supplied (variant-local generics remain existential in value type position, e.g. `Expr<Int>::Pack(_)`);
   - `V`'s GADT result constraints are not concretely refuted against `E` (`Expr<String>::IntLit(_)` is rejected at formation, while unrefuted generic cases such as `Expr<T>::IntLit(_)` are permitted).
3. **Subtyping and disjointness:**
   - `E1::V <: E2::V` iff `E1 <: E2` for the same variant `V`.
   - `E::V <: E` (and transitively `E::V <: Any`).
   - Distinct variants of the same sum are disjoint: `E::V1 & E::V2 == Never` and `E::V1 </: E::V2`.
   - `E </: E::V`, even for single-variant sums, preserving the root-surface invariant.
4. **Fresh-construction widening and inference:** Direct variant construction expressions (such as `Option<Int>::None`, `Option::Some(15)`, `Secret::Item(...)`, and contextually resolved `None` / `Some(15)`) retain a *fresh* exact-case type for direct evaluation (enabling inline case-only member access such as `Secret::Item(7, secret: 1000).reveal`) and for checking against expected types that explicitly preserve exact cases (`ExactCase`, unions containing `ExactCase`, or inference annotations containing `ExactCase`). At unannotated inference boundaries (`let`, `let mut`, `const`, generic call arguments, compound literals, unannotated callable/closure returns, unannotated `if`/`match` branch joins, and `&Variant` callable references), fresh constructions widen to their enclosing sum type (`Option<Int>`, `Secret`). Values with non-fresh exact-case types—explicitly annotated bindings (`let x: Option<Int>::Some(_) = Some(15)`), explicitly typed returns (`fn f() -> Option<Int>::Some(_)`), and flow-refined reads (`match`, `if let`, `while let`, `is`)—preserve their exact-case type across subsequent inference boundaries.
5. **Canonical display and value-position separation:** Canonical display formatting prints formal source syntax (`Option<Int>::None`, `Option<Int>::Some(_)`), matching runtime `TypeForm.display`. In value position, `Option<Int>::None` continues to construct the singleton value rather than a reified `Type` object. In type position (`: T`, `-> T`, `is T`, `v is T`, generic arguments, unions, type aliases, `where` clauses), it denotes the exact-case proper type.

## Applicable exact cases

For a particular exact applied enum root type, an **applicable exact case** is a variant case whose result specialization and declared constraints admit an instantiation of that root type. Ordinary non-GADT variants are applicable whenever they belong to that exact applied enum. A GADT-style variant whose result equations make the case impossible for that root application is not applicable to that application.

Closed-case behavior completeness is quantified over applicable exact cases. This prevents an impossible GADT case from creating a witness obligation while preserving the closed-world requirement for every inhabitable case.

---

# Closed Sum Semantics

## The variant set is closed

The cases declared by a sum-shaped `data` declaration form the complete case
set of that closed sum.

```telos
data Direction {
  North
  South
  East
  West
}
```

No `impl`, import, extension module, trait conformance, runtime reflection operation, or later declaration may add another variant to `Direction`.

The set of variants is therefore available to static reasoning such as exhaustiveness analysis.

> **Closed-world invariant**
>
> The case set belongs exclusively to the sum-shaped `data` declaration and
> cannot be extended by behavior declarations.

## Variant order and identity

Source declaration order may be observable where another Telos specification explicitly assigns significance to it, such as reflection presentation or derived ordering policy.

Variant semantic identity does not depend on a particular runtime discriminant value.

An implementation may assign physical tags, reorder internal tables, or use specialized encodings as long as all language-defined observations remain unchanged.

The source declaration must therefore not be interpreted as defining a stable ABI discriminant unless another specification explicitly establishes such a guarantee.

---

# Variant Payloads

## Product-shaped payloads

A variant may carry a payload.

```telos
data Expression {
  Literal(_ value: Int)
  Add(_ left: Expression, _ right: Expression)
}
```

The payload is product-shaped semantic state belonging to that exact case.

`Expression::Literal(_)` carries one component:

```text
value
```

`Expression::Add(_, _)` carries:

```text
left
right
```

Payload components are part of the exact case's semantic state.

They are not ordinary hidden mutable fields injected into the enum root.

## Payload components

A payload component has semantic identity within its variant.

Its name, position, type, and argument shape are determined by the variant declaration.

Payload components may be made available to exact-case behavior and pattern bindings according to the ordinary rules of the language.

An implementation may use shared product-storage machinery for enum payloads, data objects, Tuple, or Record without collapsing their semantic categories.

> **Payload invariant**
>
> Variant payload state belongs to the exact case. Shared physical product representation does not turn the variant into `data`, Tuple, or Record.

## Logical payload order

The variant declaration determines logical payload component order.

Physical storage order is not part of the semantic contract unless another specification explicitly makes it observable.

Construction and pattern matching operate on logical component identity and argument shape rather than physical offsets.

---

# Variant Construction and Associated Lookup

## Associated and contextual construction

Every variant constructor is semantically associated with its owning sum-shaped
`data` declaration. Explicit qualification is always available:

```telos
Option::Some(42)
Result::Error(error)
```

When the expected type determines the owning sum, value construction may use the
bare declared variant name:

```telos
let some: Option<Int> = Some(42)
let failed: Result<Int, IOError> = Error(error)
```

The same contextual rule applies to nullary variants and constructor defaults:

```telos
data SessionState {
  New
  Active
}

let state: SessionState = New
```

If expected-type information does not select one owning sum unambiguously,
qualification is required. Member-style pseudo-variant syntax such as `.new` is
not variant construction.

Bare spelling is surface contextual resolution only. The associated constructor
still belongs semantically to the variant and owning sum.

A variant constructor is not an ordinary class-side method merely because it is
callable. Its identity remains variant/associated-constructor identity.

Callable-reference and exact-case-type syntax continues to use explicit associated
qualification unless another callable-reference specification explicitly defines a
contextual shorthand.

## Callable references

Construction and callable reference are distinct operations.

Construction:

```telos
Option::Some(42)
```

Callable reference:

```telos
&Option::Some(_)
```

or, for a compatible variadic shape:

```telos
&Option::Some(...)
```

The `&` form denotes a reference to the associated callable.

The non-`&` form invokes construction.

> **Syntax invariant**
>
> `Option::Some(_)` in an exact-case `impl` target is not a callable reference. `&Option::Some(_)` is a callable reference.

## Constructor identity and variant identity

A constructor provides a way to create a variant value. It does not replace the semantic identity of the variant.

Conceptually:

```text
variant identity
    ≠
constructor callable identity
```

Reflection may expose both where appropriate.

## Constructor evaluation order

Argument expressions used to construct a variant follow ordinary Telos call-expression evaluation order.

Physical payload layout must not reorder observable source evaluation.

For example, if labeled arguments permit:

```telos
Pairish::Case(
  second: side2(),
  first: side1(),
)
```

then `side2()` executes before `side1()` when that is the source evaluation order, regardless of payload storage order.

---

# Nullary and Singleton Variants

A variant may carry no payload.

```telos
data Option<T> {
  Some(_ value: T)
  None
}
```

A nullary variant denotes the single value of that exact variant for the corresponding exact applied enum type.

A nullary variant is obtained through getter-shaped associated lookup. For example, `Option::None` evaluates to the singleton value of the `None` case for the inferred or explicitly supplied exact `Option<T>` application. It is not invoked as a nullary ordinary method.

The semantic value is determined by:

- the exact applied enum type; and
- the variant identity.

The implementation is not required to allocate an ordinary heap object for each occurrence of a nullary variant.

> **Singleton-case guarantee**
>
> A nullary variant denotes one semantic case value per exact applied enum type and variant identity; this does not imply a unique heap allocation.

The exact spelling and associated-reference behavior of nullary variant constructors follow the language's associated-member specification.

---

# Generic Enums

Enums participate in the ordinary Telos generic type system.

```telos
data Result<T, E> {
  Ok(_ value: T)
  Error(_ error: E)
}
```

Different exact applications are distinct exact semantic types.

```text
Result<Int, String>
Result<String, Int>
```

are not interchangeable merely because individual runtime values may use similar payload layouts.

All semantically relevant generic arguments contribute to exact applied type identity according to the general type system.

## Generic argument preservation

A runtime value whose exact applied enum type is semantically known must preserve that exact type across materialization and runtime observation boundaries.

A generic argument cannot be silently replaced by `Dynamic`, erased to the bare declaration, or reconstructed from payload runtime classes when semantic analysis already determined the exact application.

> **Reification invariant**
>
> Exact enum type information must be preserved when established by language semantics; runtime payload inspection must not invent a more precise static type than was proven.

---

# Variant-Local Generics

A variant may introduce generic parameters local to that variant where permitted by the Telos type system.

Variant-local generics participate in the exact-case type environment.

They may affect:

- payload component types;
- exact-case refinement;
- GADT result specialization;
- root-requirement specialization;
- exact-case behavior checking.

Variant-local generic parameters are scoped according to the variant declaration and are not automatically parameters of unrelated variants.

> **Locality invariant**
>
> A variant-local generic parameter contributes to that variant's exact-case semantics without becoming a new parameter of the enum root as a whole.

The exact declaration syntax and generic constraint grammar follow the general generic-type specification.

---

# GADT and Result Specialization

Telos enums may express variant-specific result specialization where supported by the type system.

Such enums require exact-case reasoning that is stronger than ordinary tagged-union checking.

Pattern matching or exact construction may refine:

- the active variant;
- generic substitutions;
- result-type equations;
- variant-local generic bindings;
- other case-specific type facts.

These refinements form the **case type environment**.

Exact-case behavior must be checked under that environment.

> **GADT specialization guarantee**
>
> Case-specific behavior and requirement witnessing are validated after applying the exact case's type refinements, not by comparing unspecialized root signatures mechanically.

The specification of the general type solver, equality constraints, and generic inference remains authoritative for how such refinements are represented and proven.

---

# Pattern Matching

## Variant patterns

Pattern matching decomposes enum values by semantic variant identity.

A variant pattern selects a specific variant and may bind payload components.

Conceptually:

```telos
match expression {
  Expression::Literal(value) => ...
  Expression::Add(left, right) => ...
}
```

Product-shaped payload decomposition, nominal product syntax, projected
candidate selection and witness privacy are governed by the authoritative
[product decomposition](../product/decomposition-and-reflection.md) and
[sum payload](../product/sums-and-variants.md) specifications.

A successful single-candidate variant pattern refines the matched value to
the corresponding exact case within the branch. A projected pattern admitting
multiple reachable exact cases establishes their common valid facts, not an
arbitrary single exact-case identity.

## Case refinement

Inside a branch that proves an exact case, the type system may expose:

- the variant payload;
- exact-case-only members;
- GADT refinements;
- variant-local generic facts.

For example, after proving an `Expression::Literal(_)` case, behavior declared only for that case may become statically available.

## Exhaustiveness

Because an enum's variant set is closed, the compiler may determine whether a match covers every possible case.

Exhaustiveness operates over semantic variants and their type refinements, not over runtime discriminant integers.

For GADTs, exhaustiveness may consider case impossibility established by type constraints.

The exact exhaustiveness algorithm is not part of the source-language contract, but it must preserve the language's closed-sum and type-refinement semantics.

## Unreachable cases

Where type refinement proves that a variant cannot occur for a particular scrutinee type, the corresponding pattern may be diagnosed as unreachable according to the general pattern-matching rules.

Whether behavior is written inline or in an inherent `impl` does not change
pattern semantics.

> **Separation invariant**
>
> Pattern matching decomposes the closed sum. Inline bodies and `impl`
> declarations contribute behavior. Neither mechanism defines case identity or
> structural payload shape.

---

# Behavior Declaration Placement

Enum behavior may be declared inline or through inherent implementation
declarations.

Inline root behavior appears after the variant region:

```telos
data Expression {
  Literal(_ value: Int)
  Add(_ left: Expression, _ right: Expression)

  evaluate -> Int
  precedence -> Int = 100
}
```

An attached variant body declares behavior on that exact case:

```telos
data Expression {
  Literal(_ value: Int) {
    evaluate -> Int = value
  }

  Add(_ left: Expression, _ right: Expression) {
    evaluate -> Int = left.evaluate + right.evaluate
  }

  evaluate -> Int
}
```

The equivalent behavior may be placed in `impl Expression` and
`impl Expression::Variant(...)`.

Inline and external forms contribute to the same semantic owner. They share ordinary
selector conflicts, visibility rules, generic applicability, and provenance
requirements. A selector cannot be declared twice merely by splitting declarations
between an inline body and an `impl`.

An attached variant body is behavior-only. It cannot add fields, product components,
or any other state; all exact-case state belongs to the variant payload declaration.

The general rules governing implementation ownership, member selectors, visibility,
conflicts, and generic applicability are defined by the implementation-declaration
specification.

---

# Receiver and Payload Scope in Enum Behavior

Root behavior, whether inline or in `impl Root`, is checked with `Self` denoting
the enum-root target under the applicable generic substitution. Root behavior may use
root structural requirements and root behavior, but cannot assume a particular
variant-local payload component without refinement.

Exact-case behavior, whether in an attached variant body or an exact-case `impl`,
is checked with `Self` denoting that exact-case target. The exact case's payload
components participate in ordinary implicit-receiver member lookup. Thus, for:

```telos
impl Expression::Literal(_) {
  evaluate -> Int { value }
}
```

`value` denotes the `Literal` case's payload component on `self`; it is not a new lexical variable introduced by the `impl` header. The same component remains accessible through the ordinary explicit receiver form where that form is permitted by Telos member syntax.

Variant-local generic parameters and GADT refinements that belong to the exact case are in the implementation's case type environment.

> **Receiver-context invariant**
>
> Root behavior is checked against root contracts; exact-case behavior is checked
> against exact-case structure and refinements. Variant-local payload access never
> leaks onto the root, while satisfied root structural requirements are available on
> the root.

---

# Enum Root Behavior

## Root member declarations

A root member may be declared inline after the variant region or through an inherent
implementation targeting the enum root:

```telos
data Expression {
  Literal(_ value: Int)
  Add(_ left: Expression, _ right: Expression)

  evaluate -> Int
  precedence -> Int = 100
}
```

or equivalently, as an organizational form:

```telos
impl Expression {
  evaluate -> Int
  precedence -> Int { 100 }
}
```

Both forms declare behavior on the same root type and in the same coherence domain.

A root member is explicitly part of the enum root's behavior surface.

A root member may be invoked on a receiver typed as the enum root, subject to ordinary visibility and member-resolution rules.

Exact-case behavior that corresponds to that root member participates in closed-case dispatch.

## Root requirements

A root behavior declaration without a body is a **closed enum root requirement**,
whether written inline or in `impl`.

```telos
data Expression {
  Literal(_ value: Int)
  Add(_ left: Expression, _ right: Expression)

  evaluate -> Int
}
```

The requirement states that every applicable exact case of `Expression` must provide a compatible implementation.

Because the enum's variants are closed, this requirement is checked over the closed set of cases.

A root requirement is not a trait requirement and does not create a reusable conformance relationship.

> **Closed-contract invariant**
>
> An enum root requirement quantifies over the closed cases of one enum. It is not a hidden or synthesized trait.

## Root defaults

A root behavior declaration with a body is a **root default implementation**,
whether written inline or in `impl`.

```telos
data Expression {
  Literal(_ value: Int)
  Add(_ left: Expression, _ right: Expression)

  precedence -> Int = 100
}
```

The default supplies behavior for exact cases that do not provide a more specific exact-case implementation of the same root member.

A root default remains semantically associated with the enum root contract.

It is not copied into each variant as an unrelated callable declaration.

## Root behavior identity

A root requirement or root default has semantic identity distinct from each exact-case callable that may satisfy or override it.

Conceptually:

```text
Expression.evaluate
    root requirement identity

Expression::Literal.evaluate
    exact-case callable identity

Expression::Add.evaluate
    exact-case callable identity
```

The exact-case callables may witness the root requirement, but they are not the same semantic entity.

---

# Exact-Case Behavior Declarations

Exact-case behavior may be attached directly to a variant declaration:

```telos
data Expression {
  Literal(_ value: Int) {
    evaluate -> Int = value
  }

  Add(_ left: Expression, _ right: Expression) {
    evaluate -> Int = left.evaluate + right.evaluate
  }

  evaluate -> Int
}
```

or declared through an implementation targeting a specific variant shape:

```telos
impl Expression::Literal(_) {
  ...
}
```

The `impl` target denotes exact-case semantics; it does not invoke the constructor
and does not form a callable reference.

Both declaration placements may:

- satisfy a root behavioral requirement;
- override a root default;
- introduce case-only behavior.

They share one exact-case behavioral owner and one selector-coherence domain.

## Requirement witnesses

If the enum root declares:

```telos
impl Expression {
  evaluate -> Int
}
```

then:

```telos
impl Expression::Literal(_) {
  evaluate -> Int {
    value
  }
}
```

provides an exact-case implementation that may serve as the witness for the `Literal` case.

Every applicable exact case must have a valid witness for every applicable root requirement.

A missing witness makes the enum's behavioral contract incomplete and is a static error.

## Default overrides

If the root declares a default:

```telos
impl Expression {
  precedence -> Int {
    100
  }
}
```

an exact case may provide its own implementation:

```telos
impl Expression::Add(_, _) {
  precedence -> Int {
    10
  }
}
```

The exact-case member overrides the root default for that exact case.

Other exact cases continue to use the root default unless they provide their own override.

## Case-only behavior

An exact-case implementation may declare behavior absent from the enum root.

```telos
impl Expression::Literal(_) {
  literalValue {
    value
  }
}
```

`literalValue` is available only when the receiver is statically known to satisfy the applicable exact case.

It is not a member of the enum root.

Even if every currently declared variant independently declares a member with the same selector, that member does not become a root member unless it is explicitly declared on the root.

> **Root-surface invariant**
>
> Root behavior exists only by explicit root declaration. Repetition across cases never structurally promotes case-only behavior to the enum root.

---

# Closed-Case Requirement Satisfaction

Root structural requirements and root behavioral requirements are both closed-case
contracts: they quantify over every applicable exact case of one closed sum.

## Structural completeness

Every applicable exact case must provide a compatible projected structural component
for every applicable root structural requirement.

```telos
data Event {
  source: Source

  Created(
    _ entity: Entity,
    source: Source,
  )

  Deleted(
    _ id: EntityId,
  )
}
```

is invalid because `Deleted` has no structural witness for `source`.

A user-authored `source -> Source` getter in `Deleted` would not repair the error:
the root declaration promises common structure, not merely common behavior.

There is no root structural default. Construction policy belongs to each exact
variant, so every applicable case must own a real structural witness.

## Behavioral completeness

For every root behavioral requirement, each applicable exact case must provide a
compatible behavioral witness unless the root supplies a default.

```telos
data Expression {
  Literal(_ value: Int) {
    evaluate -> Int = value
  }

  Add(_ left: Expression, _ right: Expression) {
    evaluate -> Int = left.evaluate + right.evaluate
  }

  evaluate -> Int
}
```

is complete because both exact cases witness the root behavioral requirement.

A root default removes the need for each exact case to provide a separate behavioral
implementation unless another rule requires an override.

## Compatibility is semantic, not textual

A case declaration does not satisfy a root contract merely because names look alike.

For a behavioral requirement, compatibility is determined by the ordinary callable
contract, including selector identity, dispatch side, parameter/result compatibility,
visibility, generic substitutions, and case specialization.

For a structural requirement, the witness must first be a projected structural
component. Its synthesized getter is then checked against the specialized root
projection contract under ordinary member compatibility, including visibility.

Structural requirement identity remains distinct from the witnessing
`DataComponentId`.

## Specialize before checking

For generic or GADT sums, both structural and behavioral root requirements are
specialized to the exact case before compatibility is judged.

Conceptually:

```text
root requirement
    +
exact-case type environment
    +
variant-local generic substitutions
    +
result specialization
    ↓
specialized requirement
    compared with
exact-case structural or behavioral witness
```

Comparing an unspecialized raw root contract directly against the case declaration is
not semantically sufficient.

> **Witness-specialization invariant**
>
> Root-to-case compatibility is checked in the exact case's specialized type
> environment.

---

# Dispatch Across the Enum Root

A root-declared member establishes behavior that may be used through the enum root.

When invoked on a root-typed receiver, the selected behavior depends on the receiver's exact variant according to the enum closed-contract rules:

- use the exact-case implementation where one exists for the root member;
- otherwise use the root default where one exists;
- a root requirement without a witness is an invalid program and therefore cannot produce a valid runtime dispatch case.

The language semantics are equivalent to closed-case dispatch over the variant set.

Root structural projection uses the analogous closed-case relation without becoming
ordinary user-defined behavior:

```telos
let event: Event = ...
let source = event.source
```

selects the exact case's structural witness for the root `source` requirement. A
valid program has exactly one compatible witness for that requirement in every
applicable exact case.

The implementation is not required to perform a source-level scan of inline or
external exact-case declarations at runtime.

It may use dispatch tables, compiled case switches, specialized entry points,
case-specific projection plans, direct offsets where representation permits, or
other equivalent mechanisms.

> **Dispatch guarantee**
>
> Runtime dispatch strategy may vary, but it must preserve the statically established root/default/exact-case behavior relation.

---

# Case-Only Member Availability

A case-only member is available only when static typing establishes the required exact case or another separately specified refinement proves applicability.

For example:

```telos
impl Expression::Literal(_) {
  literalValue { value }
}
```

permits:

```text
literal.literalValue
```

when `literal` is statically known to be `Expression::Literal(_)`.

The same member is not available on an arbitrary `Expression`.

Pattern matching is one way to obtain such refinement.

Case-only behavior is not structural duck typing over the closed set of variants.

> **Availability guarantee**
>
> Exact-case-only behavior follows exact-case typing. It is never inferred onto the root from coincidental member repetition.

---

# Member Identity and Selector Rules

Enum behavior uses the ordinary Telos selector model.

Selector identity is determined by callable shape, including the language-defined combination of:

- base name;
- positional arity;
- labels;
- variadic or pack shape where applicable;
- getter/setter/index/method category;
- dispatch side.

Parameter types and return types do not independently create selector overloading.

Therefore, two incompatible concrete declarations with the same selector are conflicts rather than last-definition-wins overloads unless a separately specified dispatch mechanism applies.

## Variant-associated constructor conflicts

Variant constructors retain associated-callable identity and do not become ordinary class-side methods.

An implementation declaration cannot silently hide or replace a variant constructor by declaring a conflicting associated member with the same selector.

Such collisions are invalid according to the general implementation/member conflict rules.

> **Associated-member invariant**
>
> Variant constructors remain variants/associated callables even when ordinary behavior shares nearby namespace syntax.

---

# Enum Contracts Are Not Traits

Closed enum contracts and traits solve different problems.

An enum root requirement:

```telos
impl Expression {
  evaluate -> Int
}
```

means:

```text
every applicable exact case of this closed enum
must provide evaluate
```

A trait requirement means:

```text
any type that explicitly conforms to this reusable trait
must satisfy the requirement
```

These are not interchangeable.

An enum contract:

- is owned by one enum;
- ranges over that enum's closed variant set;
- participates in exact-case dispatch and GADT specialization;
- does not create reusable conformance evidence for unrelated types.

A trait:

- defines a reusable behavioral contract;
- may be conformed to by separately declared types;
- has separate conformance identity and witness evidence.

> **Semantic separation invariant**
>
> A closed enum requirement must not be modeled as an automatically generated trait, and trait conformance must not be used as a substitute for closed-case completeness.

---

# Generic and GADT Behavior Contracts

## Specialized root requirements

If the enum root is generic, a root requirement may itself contain references to root generic parameters.

Each exact case is checked under the exact applied enum type and the case-specific substitutions established by its variant.

## Variant-local generic witnesses

A witness declared in an exact-case `impl` may use variant-local generic parameters that are valid for that case.

Compatibility is judged after those parameters and case equations are incorporated into the case type environment.

## Result-specialized cases

For a GADT-style variant that specializes the enum's result type, the exact-case implementation is checked against the root requirement as specialized for that result.

The language must not reject a sound witness merely because the unspecialized root signature appears different before the case equations are applied.

Conversely, case specialization must not be used to accept an implementation that is incompatible after the actual exact-case substitutions are applied.

---

# Inherent Implementation Ownership

Enum root and exact-case `impl` declarations follow the general ownership/coherence rules of inherent implementation declarations.

They do not create open enums or runtime extension semantics.

Loading another module must not mutate the canonical closed-sum behavior
surface through import order.

An exact-case `impl` may contribute behavior to the exact case, but it cannot:

- introduce a new variant;
- change the variant payload shape;
- change the enum's generic parameter list;
- alter another variant;
- mutate the enum's closed-set identity.

> **Ownership invariant**
>
> `impl` may extend behavior within the language's authorized ownership boundary; it can never extend the enum's variant set or representation definition.

---

# Representation Independence

Enum semantics do not prescribe one physical representation.

An implementation may use:

- tagged values;
- boxed payloads;
- shared product storage;
- immediate encodings;
- specialized singleton encodings;
- optimized special cases;
- scalar replacement where semantically valid;
- other equivalent representations.

The physical representation of a variant does not define its semantic identity.

The following concepts remain distinct:

```text
sum-shaped data declaration identity
variant identity
exact-case type identity
runtime variant identity
physical discriminant
payload layout
reflection descriptor identity
```

An implementation may map several semantic cases to similar layouts or optimize a particular enum such as `Option` using a specialized representation.

Such choices must preserve the enum's source-level and reflective semantics.

> **Representation-freedom guarantee**
>
> Enum meaning is defined by nominal type, variant identity, payload values, and established behavioral contracts—not by a particular runtime tag or payload layout.

---

# Runtime Discriminants

A physical case discriminant is an implementation mechanism.

Unless another specification explicitly defines an ABI or serialization mapping, programs cannot rely on:

- a variant's numeric runtime tag;
- declaration-order-derived tag values;
- payload address layout;
- box identity;
- internal object category.

Pattern matching, reflection, and dispatch operate on semantic variant identity even when the implementation lowers them to physical tags.

---

# Specialized Representations

A conforming implementation may use a representation specialized for a particular enum where semantics are preserved.

For example, an option-like enum may use a native or compact representation rather than the general enum-payload representation.

Specialized representation does not create a second language category.

It must preserve:

- nominal enum identity;
- exact applied type identity;
- variant identity;
- pattern behavior;
- exact-case refinement;
- root/default/case dispatch;
- reflection guarantees;
- generic reification.

> **Optimization invariant**
>
> Representation specialization may eliminate general enum machinery. It may not eliminate enum semantics.

---

# Exact Type Reification and `Dynamic`

An enum value crossing a runtime observation boundary must preserve the exact semantic type information established by the type system.

For generic enums, this includes exact generic arguments.

A value of exact semantic type:

```text
Result<Int, String>
```

must not become merely:

```text
Result
```

or be widened to an invented:

```text
Result<Dynamic, Dynamic>
```

solely because it crosses into `Dynamic`.

Likewise, the active semantic variant must remain truthfully observable where reflection or dynamic operations expose it.

Runtime classes or payload values must not be used to reverse-engineer static generic arguments when semantic inference already established the relevant exact type.

> **Dynamic-boundary guarantee**
>
> `Dynamic` may limit static knowledge at a use site; it does not erase or fabricate the enum value's actual semantic type or variant identity.

---

# Reflection

Where Telos reflection exposes enum semantics, it must preserve the distinctions defined by this specification.

Reflection must be capable, through the broader reflection model, of distinguishing:

- the sum-shaped `data` declaration;
- an exact applied enum type;
- a variant declaration;
- an exact-case type or equivalent case descriptor;
- variant payload components;
- root requirements;
- root defaults;
- exact-case implementations;
- witness relationships between root requirements and exact-case implementations;
- inherent implementation provenance.

A root requirement and its concrete witness are distinct reflected semantic entities.

Conceptually:

```text
Expression.evaluate
    root requirement

Expression::Literal.evaluate
    concrete callable

witness relation
    links them
```

Likewise, a root default retains its own provenance even where a particular exact case selects it.

Reflection descriptors report semantic facts; they do not become the authority that creates those facts.

The caching, lifetime, or allocation identity of reflection wrappers must not alter enum semantics.

> **Reflection invariant**
>
> Reflection must preserve declaration, variant, requirement, witness, and implementation-provenance distinctions rather than flattening them into one callable list.

---

# Exactness, Equality, and Hashing

This specification does not redefine the language-wide semantics of `===`, `==`, hashing, or derived behavior for enum values unless those operations are defined by the general value or enum relation specifications.

However, any such operation must obey representation independence.

A conforming operation must not distinguish otherwise semantically equivalent enum values merely because:

- different physical discriminants encode the same semantic variant across execution modes;
- one payload was boxed and another flattened;
- a specialized representation was used;
- immutable backing storage was shared;
- a value was rematerialized after optimization.

Where exactness observes enum case identity, it must observe semantic variant identity rather than raw runtime tag identity.

Where payload values participate, their comparison follows the applicable language-level relation rather than physical storage identity.

> **Representation-observation prohibition**
>
> Physical enum encoding is never itself a source-level equality or identity criterion unless another specification explicitly says otherwise.

---

# Exhaustiveness and Contract Completeness Are Different Analyses

Three distinct closed-sum judgments exist.

**Pattern exhaustiveness** asks whether a pattern match accounts for every possible
semantic case.

**Structural completeness** asks whether every applicable exact case satisfies every
root structural requirement with a projected structural component.

**Behavioral completeness** asks whether every applicable exact case satisfies every
root behavioral requirement or is covered by a root default.

The analyses use the same closed variant set but answer different questions.

An exhaustive match does not repair a missing structural or behavioral witness.
Likewise, complete root contracts do not make an unrelated pattern match exhaustive.

> **Analysis-separation invariant**
>
> Closed-sum exhaustiveness, structural completeness, and behavioral completeness
> share case knowledge but remain distinct semantic judgments.

---

# Invalid Programs

The following categories are invalid under the enum semantics defined here.

## Invalid sum-body phase transition

A sum body must preserve the order:

```text
root structural requirements -> variants -> root behavior
```

A component-shaped root declaration after the first variant is invalid. A variant
after root behavior has begun is invalid.

A component-shaped declaration before the first variant that uses storage/construction
syntax forbidden to root structural requirements (for example `via`, a default,
slot-only spelling, or positional addressing) is also invalid once whole-body
classification determines that the declaration is a sum.

## State inside an attached variant body

An attached variant body is behavior-only. Structural state declared there is
invalid; exact-case state belongs in the variant payload declaration.

## Adding variants through `impl`

An implementation declaration cannot add, remove, replace, or reorder the semantic variant set.

## Missing root structural witness

If an applicable exact case lacks a compatible projected structural component for a
root structural requirement, the sum definition is structurally incomplete. There is
no root structural default.

## Missing root behavioral witness

If an applicable root behavioral requirement lacks a compatible witness for an
applicable exact case and no root default supplies the behavior, the sum definition
is behaviorally incomplete.

## Incompatible witness

A matching name or selector is insufficient. Structural witnesses must be projected
structural components and must satisfy the specialized type/visibility contract.
Behavioral witnesses must satisfy the specialized callable contract.

## Conflicting concrete definitions

Two incompatible concrete members with the same selector for the same effective target are invalid unless another language feature explicitly defines the conflict-resolution mechanism.

There is no implicit last-definition-wins rule.

## Accidental root promotion

Case-only behavior cannot be invoked on the root merely because all or many current variants independently provide similarly shaped members.

## Invalid exact-case target

An `impl` target purporting to identify an exact case must resolve to a valid variant shape of the enum under the implementation-declaration rules.

## Unauthorized inherent implementation

An enum root or exact-case implementation declared outside the language's authorized ownership boundary is invalid.

## Variant/associated-member collision

An implementation member that conflicts with a variant constructor or other associated member in a namespace where the language defines them as colliding is invalid.

## Invalid generic or GADT specialization

A case implementation that assumes type equations or generic substitutions not actually established by the exact case is invalid.

---

# Diagnostics

Diagnostics must distinguish materially different semantic failures.

Useful diagnostic categories include:

- invalid sum-body phase transition;
- storage/construction syntax used on a root structural requirement;
- structural declaration inside an attached variant behavior body;
- unresolved or malformed variant declaration;
- invalid variant constructor arguments;
- invalid exact-case `impl` target;
- missing exact-case structural witness for a root structural requirement;
- non-structural or slot-only declaration offered as a structural witness;
- incompatible structural witness after specialization;
- missing exact-case behavioral witness for a root behavioral requirement;
- incompatible behavioral witness after specialization;
- duplicate or conflicting root member;
- duplicate or conflicting exact-case member;
- case-only member used through an insufficiently refined receiver;
- unauthorized inherent `impl`;
- associated-member/variant-constructor collision;
- unreachable enum pattern;
- non-exhaustive match.

The exact diagnostic codes and wording are implementation concerns, but diagnostics must preserve the semantic distinction between these failures.

A missing witness must not be reported merely as a generic “method not found” or
“property not found” error when doing so would erase the stronger closed-world
contract established by the root requirement.

---


# Cross-Spec Ownership

Enums are nominal closed sums, not structural products or open class hierarchies.
Exact-variant payloads reuse the product component model, but root structural
requirements are contracts over case-owned products rather than root product
coordinates. A sum root therefore remains `Sum`, not `Product`, even when every
case witnesses common structural projections.

Trait conformance is independent of a sum's closed structural and behavioral
contracts. A root sum requirement creates no trait-conformance evidence, and a trait
requirement does not become a sum-root requirement merely because the target is a
sum.

[Implementation Declarations](impl.md) owns common `impl` syntax, target resolution,
authorization, generic scope, conditional applicability, selector conflicts,
visibility, and provenance. This specification owns root structural requirements,
root behavior/defaults, exact-case structural witnesses, and exact-case
behavioral witnesses/overrides.

---

# Reserved and Separately Specified Questions

The following matters are intentionally not settled by this document unless another Telos specification already defines them.

## Derived enum behavior

Automatic derivation or synthesis of:

```text
==
hash
toString
ordering
serialization
copy/update helpers
```

is specified separately.

The representation-independence requirements of this document still apply to any such behavior.

## Stable ABI and discriminants

No stable numeric discriminant or binary layout is implied by an ordinary
sum-shaped `data` declaration.

Any FFI or stable-representation feature requires a separate explicit language contract.

## Trait conformance syntax details

Traits, witness selection, coherence, associated types, and conditional conformance are governed by the trait specification.

## Constrained inherent impl overlap

General rules for overlap or specialization among constrained inherent `impl` declarations belong to the implementation-declaration specification.

This enum specification assumes only that the applicable implementation set has been determined according to those rules.

## Pattern surface syntax

This document specifies variant-pattern semantics but does not independently redesign the language's pattern syntax.

## Class-side/metatype behavior

Any future class-side trait or metatype feature is outside the enum semantic model described here.

---
