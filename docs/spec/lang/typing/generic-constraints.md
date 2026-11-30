# Generic Constraints

> **Migration scope:** existing semantic contract retained; not a fresh implementation certification. Newer accepted product, callable, type-form, reflection and diagnostic owners take precedence where their contracts overlap.

**Status:** Normative  
**Language area:** Type system, generics, trait conformance  
**Implementation checkpoint:** LANG005.C6  
**Specification role:** Authoritative specification of Telos generic constraints

A generic declaration introduces abstract type-level entities. A `where` clause states propositions that must hold about them.

> **Core rule:** generic code is checked under its declared constraints; every concrete specialization or invocation must satisfy the corresponding obligations.

This specification defines constraint syntax and semantics. Solver algorithms, evidence representation, bytecode/runtime transport, caching, and incremental mechanics are non-normative.

---

## 1. Language model

Generic executable behavior is method-based. Top-level `fn` declarations are module functions: receiverless methods held by the module's class ([Module Functions](../callables/functions.md), [TDR-0099](../../../decisions/accepted/0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md)). They follow the method rules for generic contracts.

`where` clauses may occur on declaration forms that admit generic contracts, including:

- classes, data declarations, enums, and traits;
- inherent and conformance `impl` declarations;
- type aliases;
- methods, module functions, and other generic behavior members;
- variant constructors where the ADT/GADT grammar permits constructor-specific constraints.

Example:

```telos
trait Printable {
  print -> String
}

class Renderer {
  render<T>(_ value: T) -> String
      where T |= Printable
  {
    value.print
  }
}
```

This specification does not introduce any free-function declaration form.

---

## 2. Relations

Telos generic constraints use four distinct relations:

| Syntax | Meaning |
|---|---|
| `:` | generic binder-domain classification; kind constraint in `where` |
| `|=` | trait conformance |
| `<:` | subtyping |
| `==` | canonical type equivalence |

Supporting syntax:

| Syntax | Meaning |
|---|---|
| `+` | conjunction of trait requirements on one subject |
| `=` | associated-type specialization inside a trait application |
| `::` | type-member lookup/projection; associated-type projection is one specialization |

They must not be conflated. In particular:

- conformance is neither subtyping nor structural method matching;
- kinding is not conformance;
- `==` is neither assignment nor ordinary runtime equality;
- `+` creates no intersection type or synthetic trait;
- `Dynamic` is not automatic proof of a static constraint.

The `Narrow<B>` trait used by runtime type values follows the same rule: a generic
declaration requires concrete trait evidence with `where T |= Narrow<B>`. A bare trait is not a proper value type; explicit existential `any Tr` types are governed by the current trait and type-form owners. No blanket TestOf-to-Narrow witness is assumed. See [Type Values](type-values.md) and
[Type Tests](type-tests.md).

Constraints in one `where` clause are conjunctive and source-order independent.

---

## 3. Generic parameters and `where`

Generic parameter lists bind parameters:

```telos
<T>
<T, U>
<F, A, B>
```

Where the declaration form permits parameter-domain annotations, a binder may
classify a parameter directly:

```telos
<F: Type -> Type, P: PositionalPack<Type>, I: Int>
```

`F` is a type-level callable-domain parameter. `P` is a static Pack of `Type` values.
`I` is a compile-time value parameter in the `Int` domain; `Int` is not treated as a
kind merely because the value is compile time. The complete domain model is owned by
[Type-Level Domains](type-level-domains.md).

Trait, subtype, and equivalence bounds belong in `where`:

```telos
class Box<T>
    where T |= Printable
{
  ...
}
```

not:

```telos
class Box<T: Printable> {
  ...
}
```

Explicit kind constraints may also be written in `where`:

```telos
where F: Type -> Type
```

“Classifier expression” is the semantic/static-expression category defined by
[Type-Level and Static Domains §6](type-level-domains.md#6-classifier-positions-and-elaboration); it is not restricted by definition to the compiler's current type-annotation AST representation.

If a declaration form also admits a kind annotation directly on a generic binder, both spellings contribute to the same parameter-kind contract and must agree.

`where` constrains already-bound or otherwise-resolvable names. It never
introduces an implicit generic parameter. Binder annotations establish a
parameter's domain; `where` remains the proposition/obligation language and
does not need a redundant `where I: Int` restatement for a const parameter.

Line breaks are non-semantic.

---

## 4. Grammar

The exact grammars of `TypeExpression`, `TypeLevelExpression`, `ProperTypeExpression`, `TraitReference`, and `Classifier` are owned by their respective specifications ([Type-Level and Static Domains](type-level-domains.md) §6).

```text
WhereClause
    := "where" Constraint ("," Constraint)* [","]

Constraint
    := KindConstraint
     | ConformanceConstraint
     | EquivalenceConstraint
     | SubtypeChain

KindConstraint
    := GenericParameter ":" Classifier

ConformanceConstraint
    := TypeLevelExpression "|=" TraitRequirementList

TraitRequirementList
    := TraitRequirement ("+" TraitRequirement)*

TraitRequirement
    := TraitReference
     | TraitReference "<" TraitArguments ">"

TraitArguments
    := OrdinaryTraitArguments ["," AssociatedSpecializations]
     | AssociatedSpecializations

OrdinaryTraitArguments
    := TypeExpression ("," TypeExpression)*

AssociatedSpecializations
    := AssociatedSpecialization ("," AssociatedSpecialization)*

AssociatedSpecialization
    := Identifier "=" TypeLevelExpression

EquivalenceConstraint
    := TypeLevelExpression "==" TypeLevelExpression

SubtypeChain
    := ProperTypeExpression ("<:" ProperTypeExpression)+
```

Ordinary trait arguments are positional. Once an associated specialization appears, remaining arguments must also be associated specializations.

Ordinary trait arguments remain type expressions in the initial surface.
Heterogeneous non-`Type` arguments are required initially for type-member
applications, not for general trait references. An associated specialization's
right-hand side must inhabit the associated declaration's result domain; an
unannotated associated declaration therefore still requires a proper type.

---

## 5. Parameter-domain constraints

On a generic binder, `:` states a generic parameter's classifier, a proper type. The
classifier expression is statically evaluated and elaborated: a kind expression `k`
gives `TypeForm<k>`, and a proper type `T` gives `T`
([Type-Level and Static Domains §6](type-level-domains.md)). In a `where` clause, the
initial constraint grammar retains only kind constraints over an already-bound
parameter:

```telos
where F: Type -> Type
```

The equivalent binder annotation is `F: Type -> Type`. A compile-time value
parameter is instead declared on its binder:

```telos
<I: Int>
```

means that `I` is a static value classified by `Int`, not that `Int` becomes a kind. `Int` remains a proper
type of kind `Type`. This specification does not introduce `where I: Int` as
a redundant restatement. Neither form states trait conformance.

```telos
where
    F: Type -> Type,
    F |= Functor,
```

contains two independent propositions.

An ordinary generic parameter defaults to the classifier `Type` unless an explicit
annotation or expansion prefix supplies another classifier.

For static algorithms over ordered Packs, expansion binders capture the corresponding
Pack lane:

```text
*Ts      -> positional Pack capture
**Ls     -> labeled Pack capture
***Es    -> complete Pack capture
```

Each binder captures a static pack value: `*Ts` is classified by `PositionalPack<Type>`,
`**Ls` by `LabeledPack<Type>`, and `***Es` by `CompletePack<Type>`. A classifier on a
prefixed binder names the element classifier, so `<*Ns: Int>` is classified by
`PositionalPack<Int>`. Packs of types are values, not kinds. Binder classifiers are
owned by [Type-Level Domains §7](type-level-domains.md).

Expansion punctuation is also used by structural owner grammars. A Record field/tail
form such as `Record<**Fs>` is interpreted by the Record/unordered-product grammar and
does not become an ordered LabeledPack merely because it uses `**`.

The parameter's checked classifier therefore comes from the declaration/form that
owns the binder, not from punctuation alone. A Record field binder `**Fs` is classified
by `TypeForm<Row(Type)>`. Unordered row correlation and public reflection use the
UnorderedShape/tail model from [Structural Products](../product/recognized-products.md).

Kind polymorphism uses ordinary binders: `<K: Kind, T: K>` and `<T: Type, x: T>` are
telescopes in which later classifiers mention earlier binders classified by `Kind` or
`Type` ([Type-Level Domains §8](type-level-domains.md)). Refined carriers such as
`<T: SubtypeOf<B>>` are rejected in favor of `<T> where T <: B`.

A `where` kind constraint directly constrains a generic parameter. Compound type expressions are kind-checked through ordinary type formation.

The type-level-domain specification owns domain syntax, canonical domain
identity, application, partial application, and restricted compile-time terms.

---

## 6. Conformance constraints

Trait conformance uses `|=`:

```telos
where T |= Printable
```

Semantically:

```text
Conforms(T, Printable)
```

Conformance is nominal and evidence-based. Matching selectors or method shapes do not prove it.

The subject may be any well-formed type-level expression whose kind is compatible with the applied trait:

```telos
T |= Printable
List<T> |= Serializable
I::Item |= Hashable
```

Higher-kinded subjects are permitted when the trait subject kind admits them:

```telos
where
    F: Type -> Type,
    F |= Functor,
```

A generic conformance constraint supplies **assumed evidence** while checking the generic body. At a concrete specialization or invocation, the instantiated obligation must be discharged by valid evidence.

Assumed generic evidence is not a fabricated concrete `impl`, witness, or exact conformance identity.

### Guarded derived-conformance rules

A guarded generic-target conformance rule has the form:

```telos
impl<I> Iterate for I
    where I |= Iter
{
  type Item = <I as Iter>::Item
  type Cursor = I
  iter -> I = self
}
```

The rule's `where` clause is an ordinary generic signature. The trait's own
generic contract is entailed by conformance evidence: `Self` is instantiated
from the concrete conformance subject, and the contract's constraints are
proved in the same evidence environment. The rule therefore supplies no
reverse search and does not make a subject conform merely because it has
members with matching names.

Rule application succeeds only after every antecedent obligation and the
consequent trait contract is proven. The resulting evidence preserves the
selected rule, its canonical substitutions, associated bindings, and nested
antecedent evidence. Cyclic or ambiguous rule applications are not successful
proofs and do not publish partial evidence.

`Dynamic` does not satisfy `T |= Trait` merely because runtime dispatch is possible.

---

## 7. Same-subject conjunction

`+` is shorthand for multiple conformance obligations on the same subject:

```telos
where T |= Printable + Hashable
```

is equivalent to:

```telos
where
    T |= Printable,
    T |= Hashable,
```

No combined trait is created. Operand order is irrelevant.

Associated specialization binds inside its immediate trait requirement:

```telos
where T |= Iter<Item = A> + Printable
```

means:

```text
T |= Iter<Item = A>
T |= Printable
```

A comma ends the same-subject conjunction.

---

## 8. Applied traits and associated specialization

Applied trait identity includes the trait declaration and ordinary generic arguments.

```telos
trait Converts<From, To> {
  type Error
  convert(_ value: From) -> Result<To, Self::Error>
}
```

`Converts<String, Int>` and `Converts<Bytes, Int>` are distinct trait applications.

Ordinary trait arguments are positional. `Name = Value` inside a constrained
trait application means associated-type specialization, with `Value` checked
against the associated declaration's result domain:

```telos
where C |= Converts<A, B, Error = E>
```

Here `A` and `B` are ordinary arguments and `Error = E` constrains `Converts::Error`.

A bound:

```telos
where I |= Iter<Item = User>
```

states:

```text
I |= Iter
<I as Iter>::Item == User
```

Single `=` is used only for this structured specialization syntax. General equivalence uses `==`.

The same associated requirement may appear at most once in one trait application:

```telos
Iter<Item = A, Item = B>   // invalid
Iter<Item = A, Item = A>   // invalid
```

Associated specialization expresses exact equivalence only. Other relations remain top-level constraints:

```telos
where
    I |= Iter,
    I::Item <: Entity,
```

---

## 9. Type-member projections

Generic constraints may use contextual or qualified type-member projections.
Trait-associated projections are one kind of type member. Domain-native
projections such as `P::Map<F>` are governed by [Type Members](type-members.md)
and [Structural Products](../product/recognized-products.md); they do not require trait
conformance evidence merely because they use `::`.

### Contextual

```telos
T::Item
Self::Item
```

A contextual projection is valid only when the available semantic evidence identifies exactly one applicable associated requirement with that name for the subject.

If both `Iter` and `Collection` provide distinct `Item` requirements:

```telos
where T |= Iter + Collection
```

then `T::Item` is ambiguous. Source order must not choose one.

### Qualified

```telos
<T as Iter>::Item
<T as Converts<A, B>>::Error
```

A qualified projection identifies its subject, applied trait, and trait-owned associated requirement explicitly.

It is well-formed only if the qualifying conformance can be established. Writing the projection creates that well-formedness obligation; it does not make the conformance true.

Thus:

```telos
where
    <T as Iter>::Item == <T as Collection>::Item
```

requires both qualifying conformances and then equality of the projected types.

Projection normalization uses the applicable semantic evidence and the member's
declared result domain. Trait-associated declaration identity and conformance
normalization remain owned by [Associated Types](associated-types.md); general
projection identity and symbolic/stuck/invalid states remain owned by [Type
Members](type-members.md).

---

## 10. Type equivalence

General type equivalence uses `==`:

```telos
where A == B
```

`A == B` holds when, after semantic normalization justified by the current environment, both operands denote the same canonical type.

The relation is symmetric and distinct from assignment, assignability, and gradual consistency.

Equivalence constraints participate in generic inference. Associated evidence may therefore determine a generic parameter:

```telos
class IteratorTools {
  first<I, T>(_ iterator: I) -> T
      where I |= Iter<Item = T>
  {
    ...
  }
}
```

If concrete evidence establishes `<I as Iter>::Item == User`, the constraint may determine `T = User`.

Equivalence propagates information only when the combined constraints determine it. It does not choose arbitrary substitutions from an underdetermined solution set.

`Dynamic` is not automatically equivalent to an arbitrary static type.

---

## 11. Subtype constraints

Subtyping uses `<:`:

```telos
where A <: B
```

The left operand is the subtype and the right operand the supertype.

Chains are pairwise shorthand:

```telos
where Lower <: T <: Upper
```

means:

```telos
where
    Lower <: T,
    T <: Upper,
```

Operands must be proper types of kind `Type`. This specification does not introduce higher-kinded subtyping.

Subtype constraints use Telos's ordinary subtype relation. They may constrain or validate inference, but they do not choose an arbitrary type from an underdetermined interval.

---

## 12. Lexical evidence and methods

Constraint environments compose lexically.

```telos
class Box<T>
    where T |= Printable
{
  render<U>(_ value: U) -> String
      where U |= Printable
  {
    value.print
  }
}
```

The method body is checked under both the owner's and the method's applicable constraints.

Because Telos is method-based, generic constraints compose with receiver specialization.

For:

```telos
class Box<T>
    where T |= Printable
{
  describe(_ value: T) -> String {
    value.print
  }
}
```

specializing a receiver as `Box<User>` may establish:

```text
T = User
```

but that type substitution does not itself prove:

```text
User |= Printable
```

Receiver/type specialization and conformance evidence are distinct.

A constrained generic method may forward assumed evidence when invoking another constrained generic method:

```telos
class Renderer {
  inner<T>(_ value: T) -> String
      where T |= Printable
  {
    value.print
  }

  outer<T>(_ value: T) -> String
      where T |= Printable
  {
    self.inner(value)
  }
}
```

`outer` may satisfy `inner`'s corresponding obligation with its existing assumed evidence; it need not invent an exact conformance for abstract `T`.

Initializer-local binders and constraints use the same callable-owned contract:

```telos
class Box<T> {
  _value: T
  init Self<U>(_ value: T, _ metadata: U) where U |= Printable {
    _value = value
  }
}
```

The factory callable owns `U` and its constraints. An initializer call infers
or otherwise supplies generic arguments under the ordinary callable rules.
The paired instance body is checked under the selected generic environment and
does not introduce another binder identity.

### Branch-local assumptions from proof conditions

The direct compiler-owned proof predicates `Conforms`, `Equivalent`, and
`Subtype` may supply temporary assumptions inside proof-refining condition
regions ([Static Evaluation §7.1](static-evaluation.md#71-proof-refining-conditions),
[TDR-0106](../../../decisions/accepted/0106-proof-predicates-are-proof-refining-conditions.md)).
The positive region treats a proven goal like an assumed generic obligation.
For example, a proven `Conforms<T, Iter>` may justify forming
`<T as Iter>::Item` in that region without selecting an exact conformance
for abstract `T`.

These assumptions are limited to the region and to static contexts. A
predicate result stored in a `let` binding or wrapped in a user `type` alias
does not carry evidence. The false region records negative facts for
reachability only; it never supplies a constraint. At control-flow joins,
only facts common to reachable predecessors survive. An early exit may make a
positive fact available on the remaining path. Facts do not satisfy a
signature's declared `where` obligations after their region ends and do not
propagate across function boundaries.

For short-circuit conditions, a direct proof on the left of `and` is available
while checking the right operand. For `or`, check the right operand under the
left operand's false facts; those facts are for pruning only. Proof conditions
joined by `or` add no positive facts to the true region in this version. This
restriction concerns generic type-relation evidence; the value refinements
specified for `is` remain separate.

In a runtime-lowered body, an open proof-refining condition is rejected. A
closed exact predicate may be decided statically. No runtime evidence slot is
created for a branch-local assumption; callers may still supply evidence
through the ordinary declared generic constraints of the callable.

---

## 13. Instantiation and inference

At a concrete generic use, every declared constraint is instantiated under the selected type substitutions and must be satisfied.

Information may come from:

- receiver specialization;
- explicit generic arguments;
- argument types;
- expected result types;
- enclosing generic assumptions;
- exact conformance evidence;
- associated-type bindings;
- equivalence and subtype constraints.

Solver order is not source semantics.

A direct bound such as:

```telos
where T |= Printable
```

does not authorize the compiler to choose an arbitrary printable type for otherwise-undetermined `T`.

Associated specialization and equivalence may constrain inference once their subject is known:

```telos
where I |= Iter<Item = T>
```

may determine `T` from `I`'s associated evidence.

The reverse does not authorize open-world existential search. Knowing `T = User` does not permit searching for an arbitrary `I` satisfying `I |= Iter<Item = User>`.

### Contextual inference for empty list literals

An empty list literal contributes its known outer constructor, `List`, even
though it contributes no element-value evidence. When a generic parameter is
constrained by a canonical `List<T>` conformance and its associated binding
determines `T`, inference may use that binding to specialize the literal. For
example, an empty list passed to a parameter `I` with
`I |= Iterate, <I as Iterate>::Item == Float` may be inferred as
`List<Float>` when the canonical `List<T> |= Iterate` conformance binds
`Iterate::Item` to `T`.

This rule does not search for an arbitrary type satisfying the conformance
bound. The literal fixes the candidate constructor as `List`; only its element
argument is inferred from the uniquely applicable canonical conformance and
associated equality. The resulting call must carry the ordinary canonical
conformance evidence for `List<Float>`. If the context does not uniquely
determine the element type, the literal remains underconstrained. A bare
`Iterate` bound, without an item equality or other element evidence, does not
authorize choosing an element type.

---

## 14. Conditional conformance

A conformance may itself carry generic constraints:

```telos
impl<T> Printable for List<T>
    where T |= Printable
{
  ...
}
```

`List<T> |= Printable` is valid only when the nested obligation `T |= Printable` is satisfied.

Conditional conformances may depend on any constraints valid for the `impl`, including associated specialization, equivalence, and subtype constraints.

Trait candidate selection, overlap, and coherence remain governed by the trait/conformance specification. This specification introduces no "most specific wins" rule.

A recursive obligation cycle is not proof by itself and must not be treated as automatic success or `Dynamic`.

---

## 15. Canonicalization, duplicates, and satisfiability

Surface syntax denotes canonical propositions.

These are semantically equivalent:

```telos
where T |= A + B
```

```telos
where
    T |= B,
    T |= A,
```

Likewise, subtype chains are equivalent to their pairwise expansion.

Exact duplicate top-level constraints are redundant:

```telos
where
    T |= Printable,
    T |= Printable,
```

They create one semantic obligation, not two.

This differs from duplicate associated specialization inside one trait application, which is invalid.

Distinct applied traits are not duplicates:

```telos
where T |= Trait<A> + Trait<B>
```

when the two trait applications are distinct.

A generic declaration is invalid when its constraint set is statically provably inconsistent. Obligations that depend on later substitutions may remain conditional until specialization.

Canonical meaning is independent of source ordering, `+` grouping, and duplicate top-level obligations.

---

## 16. Declaration-specific use

### Type aliases

A constrained alias retains its generic contract:

```telos
type Items<I> = List<<I as Iter>::Item>
    where I |= Iter
```

Using the alias requires its instantiated constraints to hold. Alias expansion does not discard them.

### Variant constructors and GADTs

Where the ADT/GADT grammar permits constructor-specific generic parameters or `where` clauses, those constraints belong to the constructor's contract.

Construction must satisfy them. A successful pattern match may expose proven constructor equalities or evidence to the matching branch according to the GADT/pattern specification.

### Class initializers

An initializer may declare callable-local generic parameters and `where`
constraints. The factory's canonical callable identity owns those parameters;
its paired instance initializer consumes the same substitutions and evidence.
Initializer selector identity remains owner, dispatch side, and selector, so
generic binders do not create overload slots.

### `Self`

`Self` may occur in a constraint only where the enclosing declaration already defines it:

```telos
where Self |= SomeTrait
```

```telos
where <Self as Iter>::Item == T
```

`where` never introduces `Self`.

---

## 17. Diagnostics

Diagnostics must preserve important semantic distinctions, especially:

- kind mismatch vs conformance failure;
- missing vs ambiguous conformance;
- unknown vs ambiguous associated projection;
- duplicate associated specialization vs unsatisfied equality;
- underdetermined inference vs refuted constraint;
- dynamic boundary vs static proof.

Clear operator mistakes should identify the proper relation:

```telos
where T: Printable
```

is invalid when `Printable` is a trait; use `T |= Printable`.

```telos
where T::Item = User
```

is invalid as standalone equivalence; use `T::Item == User`.

```telos
where T |= Iter<Item == User>
```

is invalid specialization syntax; use `Item = User`.

---

## 18. Non-features and ownership

This specification does not define:

- supertraits;
- trait objects or existential trait types;
- general intersection types or a general type-level meaning for `+`;
- higher-kinded subtyping;
- user-defined constraint operators;
- open-world existential search for a type satisfying a bound;
- automatic runtime conformance checks for `Dynamic`;
- arbitrary user-defined type families or arbitrary compile-time execution;
- general nominal or trait const-generics beyond the initial type-member and
  structural-operation surface.

Neighboring specifications remain authoritative for:

- generic parameter binding, kinds, and type formation;
- type-level domains, packs, rows, compile-time value terms, and domain
  classification;
- general type-member declaration, lookup, application, and projection
  normalization;
- trait identity, conformance, witnesses, defaults, and coherence;
- trait-associated ownership, conformance bindings, and evidence-based
  normalization;
- subtyping and canonical type equivalence;
- ADT/GADT syntax and branch refinement;
- method selectors, receiver semantics, method references, and invocation.

Implementation specifications own solver architecture, evidence storage and transport, runtime environments, caching, incremental invalidation, and cycle-detection mechanics.

---

## 19. Normative summary

```text
F: Type -> Type
    parameter-domain classification as Kind(Type -> Type)

I: Int
    binder-domain classification as Const(Int), not kinding by Int

T |= Printable
    nominal trait-conformance obligation

T |= A + B
    two independent conformance obligations on T

I |= Iter<Item = User>
    I |= Iter
    AND
    <I as Iter>::Item == User

T::Item
    contextual associated projection; requires a unique applicable requirement

<T as Iter>::Item
    explicitly qualified associated projection

A == B
    canonical semantic type equivalence

A <: B
    subtype relation

Lower <: T <: Upper
    pairwise subtype constraints
```

The governing invariants are:

1. Generic executable behavior is method-based; module functions are methods held by the module's class.
2. `where` states proof-bearing propositions over already-bound type-level entities.
3. Conformance is nominal and evidence-based.
4. Assumed generic evidence and exact concrete evidence are distinct.
5. Receiver specialization supplies type substitution, not conformance proof.
6. Owner and method constraints compose lexically.
7. `+` creates independent same-subject obligations, not a synthetic trait.
8. Associated specialization is trait-anchored exact equivalence and uses single `=` only inside the trait application.
9. Contextual projection requires unique associated identity; qualification names that identity explicitly.
10. `==` and `<:` may constrain inference but never select arbitrary solutions.
11. Direct conformance bounds do not invent otherwise-undetermined type arguments.
12. Conditional conformance requires all nested obligations.
13. `Dynamic` is not automatic proof of a static relation.
14. Constraint meaning is canonical and source-order independent.
