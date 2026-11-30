# TDR-0101 — Classifiers are proper types; class objects denote their instances

- Proposed: 2026-10-30
- Ratified: 2026-10-30
- Status: Accepted
- Date: 2026-10-30
- Amended by: [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — object-attached classes remain ordinary class-object type values. Their denotation uses the existing `instances(k)` rule and is singleton-valued because the attached class is non-inheritable and has one canonical exact-class instance; [TDR-0108](./0108-type-descriptor-is-the-public-runtime-reification.md) — §5 and §7 retain static `Type`/`TypeForm` semantics while moving public runtime reification to source-owned `TypeDescriptor` data.
- Supersedes: none
- Amends: [TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md) §1–§4, §7–§9, §11 (the `Domain` data type, the carrier law, DOM-ETA, classifier elaboration, arrow components); [TDR-0080](./0080-data-is-a-nominal-transparent-immutable-value-product.md) (withdraws the `Domain::Values` canonicalizing exception); [TDR-0096](./0096-types-are-lazily-reified-runtime-values.md) §1, §2, §7, §8 (metaclass lattice, protocol declarations, `TypeShape`); [TDR-0097](./0097-one-membership-kernel-and-runtime-type-values-in-is.md) §2 (positive refinement); [TDR-0098](./0098-static-data-is-decided-per-value.md) §3–§4 and [TDR-0100](./0100-const-is-the-static-call-contract.md) §10 (vocabulary)
- Depends on: [TDR-0002](./0002-metaclass-tower-parallel-rule.md), [TDR-0054](./0054-class-declarations-join-the-binding-namespace.md), [TDR-0089](./0089-intrinsic-is-a-first-class-implementation-keyword.md), [TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md), [TDR-0096](./0096-types-are-lazily-reified-runtime-values.md), [TDR-0100](./0100-const-is-the-static-call-contract.md)
- Related specifications: [Type-Level and Static Domains](../../spec/lang/typing/type-level-domains.md), [Type Values](../../spec/lang/typing/type-values.md), [Type Tests §4](../../spec/lang/typing/type-tests.md), [`type.kind`](../../spec/lang/typing/type/type.kind.md), [`type.type-value`](../../spec/lang/typing/type/type.type-value.md)
- Implementation draft: [Domains, kinds, and packs](../../implementation-spec/type-system-and-callables/domains-kinds-and-packs.md), [Type values at runtime](../../implementation-spec/type-system-and-callables/type-values-runtime.md)

## Context

[TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md)
classifies static entities with the intrinsic data type
`Domain { Values(Type), Kind(Kind) }` and the carrier law
`Carrier(Values(T)) = T`, `Carrier(Kind(k)) = TypeForm<k>`. DOM-ETA forbids
`Values(TypeForm<_>)`. Together these make `Carrier` a bijection between canonical
domains and proper types. A `Domain` therefore carries no information beyond its
carrier: `<D: Domain, x: D>` means the same as `<T: Type, x: T>`. DOM-ETA exists only
to keep this redundant wrapper canonical, and it costs the one non-transparent
constructor in the language (an exception to TDR-0080). Static code that builds
`Domain::Values(t)` and matches it back can land in the `Kind` arm. The most common
binder, `<T: Type>`, elaborates only through the eta rule.

A review of the ratified set also found defects that are independent of the
classifier question:

1. **The metaclass lattice is unsound for generic classes.** Universe declares
   `native class List<T> is Collection`. By the parallel metaclass rule
   ([TDR-0002](./0002-metaclass-tower-parallel-rule.md)), `List`'s class object
   inhabits `Meta(Collection) <: Testable<Collection> <: Type = TypeForm<Kind::Type>`.
   TDR-0096 §1 also states `Meta(G) <: TypeForm<kind(G)>`, which is
   `TypeForm<Type -> Type>`. `TypeForm` is invariant in its kind, so one value has two
   kinds and T0050 fails. `class IntList is List<Int>` fails the same way: its class
   object inhabits `Meta(List)` but is a proper type.
2. **`apply` is mistyped.** It is declared to return `AnyForm`, but an arrow whose
   result is a value (`IsSubtype`) returns that value, for example `true`.
3. **The protocol is not statically callable.** TDR-0096 §7 declares the protocol as
   plain `native`, and TDR-0100 §1 excludes natives that are not `const native` from
   static evaluation. As written, `const t = Int | String` is ill-formed.
4. **`testable` drops the bound.** `impl Type { testable -> Option<Testable<Any>> }`
   loses `B` for a value of type `SubtypeOf<B>`.
5. **Positive refinement forgets the subject's type.** A runtime `x is t` refines
   `x` to `B` instead of keeping what was already known about `x`.
6. **Dependent arrow kinds are not representable.** In `data Proxy<K: Kind, T: K>` the
   second parameter's kind mentions the first. `Kind` data has no way to refer to an
   earlier binder, so `Proxy.kind` cannot be returned at runtime as closed data.
7. **`TypeShape` mixes runtime and static-only cases.** `Parameter` and `Projection`
   never occur at runtime, yet every runtime exhaustive match must cover them. Static
   code does not need them either, because `shape` on a symbolic form stays residual.
8. **The protocol shares the class-side namespace.** Class objects are type values, so
   a user class-side `display`, `apply`, or `hash` would shadow the shared type
   algebra on that class object.

An alternative revision was considered that splits semantic forms from their
descriptor values (`Forms(K)` versus `Values(TypeDescriptor<K>)`) and binds `Type` to
the kind value `Kind::Type`. See Rejected alternatives.

## Decision

### 1. A classifier is a proper type

The judgment `e ⦂ T` reads "`e` is a static inhabitant of `T`":

```text
e ⦂ T   iff   static(e) and e ∈ T          (T a proper type: the classifier)

42                ⦂ Int
Int               ⦂ Type                   (Type = TypeForm<Kind::Type>)
List              ⦂ TypeForm<Type -> Type>
Kind::Type        ⦂ Kind
Pack(Int, String) ⦂ PositionalPack<Type>
```

Type-level entities are the static inhabitants of `TypeForm<k>`. Every static entity
has one canonical classifier (DOM-CLASSIFY): `TypeForm<kind(e)>` for a type-level
entity, otherwise the canonical proper type the value is built at. The compiler's
internal split between type-level entities and ordinary static values
(`StaticValueDomain`) is derived from the classifier; it is not a source-level data
type. `Values(T)` survives only as prose and registry notation for the static
inhabitants of `T`.

The `Domain` intrinsic data type, the `Carrier` function, and DOM-ETA are retired.
`<D: Domain, x: D>` is written `<T: Type, x: T>` (`domain.retired-domain`, with a
fix-it). The withdrawn TDR-0080 exception leaves every data constructor transparent.

`Type : Type` stays as ratified in TDR-0095 §2. Telos is a programming-language type
system, not a proof assistant; it claims neither normalization nor logical consistency
for static computation, and the static budget turns divergent terms into
`BudgetExceeded`.

### 2. Kinds are arrows over classifiers

```telos
intrinsic data Kind {
    Type
    Arrow(_ parameters: PositionalPack<Parameter>, _ result: Type)
    Row(_ field: Type)
    Bound(_ level: Int)
}

intrinsic data Parameter(_ mode: BinderMode, _ element: Type)

intrinsic type BoundType<L: Int>
```

Arrow parameters and results are classifiers:

```text
kind(Vector)    = Arrow([Single Type, Single Int], Type)
kind(IsSubtype) = Arrow([Single Type, Single Type], Bool)
kind(Tuple)     = Arrow([Complete Type], Type)
kind(Record)    = Arrow([Fields Type], Type)
```

`Kind::Bound(level)` refers to an earlier parameter of the enclosing declaration's arrow
whose classifier is `Kind`; `BoundType<level>` refers to one whose classifier is
`Type`. Levels count from the first parameter of the declaration's outermost arrow.
Nested parameter arrows never bind, because higher-rank kinds remain excluded. A bound
reference is therefore closed, so kind values stay closed at runtime:

```text
kind(Proxy) = Arrow([Single Kind, Single TypeForm<Kind::Bound(0)>], Type)
kind(Apply) = Arrow([Single Type, Single Type,
                     Single TypeForm<Arrow([Single BoundType<0>], BoundType<1>)>,
                     Single BoundType<0>], BoundType<1>)
```

Application substitutes the supplied arguments for the bound levels. The classifier of
`F<A₁, …, Aₙ>` is the arrow's result after substitution. A bound reference outside an
arrow's parameters and result is `domain.unbound-reference`.

### 3. Classifier elaboration has two cases

In a classifier position the compiler statically evaluates the classifier expression
and lifts it by its static type:

```text
elab(e) = TypeForm<e>   if e : Kind
          e             if e : Type
          error         otherwise   (domain.invalid-classifier)
```

`<T>` and `<T: Type>` elaborate to `Type` directly. `<K: Kind, T: K>` elaborates to
`Kind`, then `TypeForm<K>`. In classifier position `->` still builds `Kind::Arrow`.

A classifier strictly below some `TypeForm<k>` (`SubtypeOf<B>`, `Testable<B>`,
`exact(_)`) is rejected in binder position (`domain.refined-carrier-binder`) with the
existing fix-it to the `where` form, so one generic contract keeps one canonical
signature.

Argument checking is membership: `fits(a, T) iff a ∈ T`. No subkinding follows from
`TypeForm` being invariant in its kind. A later classifier may mention only binders
classified by `Kind` or `Type` (DOM-FIRST-ORDER); those are exactly the references
`Kind::Bound` and `BoundType` can represent.

### 4. A class object denotes its instances

A class object `k`, read as a type value, denotes `instances(k)`: the proper type of
the instances of `k`'s class and its subclasses. For a non-generic class this is the
class itself. For a generic origin `G` it is the union of every application `G<…>`,
which class ancestry tests totally. Hence:

```text
exact(reify(C)) <: Meta<C> <: Testable<C> <: SubtypeOf<C> <: Type <: AnyForm <: Any
                                                    (C any class, generic or not)
```

`Meta<C>` is the surface spelling of the metaclass type of `C`: the class objects `k`
with `instances(k) <: C`. By the parallel rule, `C <: B` implies `Meta<C> <: Meta<B>`.
`Meta(G) <: TypeForm<kind(G)>` is deleted.

The constructor of a generic class is a distinct type-level entity
`G ⦂ TypeForm<kind(G)>`, and its reified value is not the class object. A class name
in value position denotes the class object
([TDR-0054](./0054-class-declarations-join-the-binding-namespace.md)). The constructor
value appears where the expected type is an arrow `TypeForm<k>` (for example
`let f: TypeForm<Type -> Type> = List`, or `Pack(List, Option)` checked against
`PositionalPack<TypeForm<Type -> Type>>`), and through the sealed accessor
`constructor` on class objects. In type positions nothing changes: `Map<List>` passes
the constructor.

Consequently `List.kind` is `Kind::Type` (the class object denotes `instances(List)`),
while `List.constructor.kind` is `Type -> Type`. A static `value is List` stays a kind
error, because the static spelling names the constructor; `value is List<Int>` and a
runtime `value is k` with `k : Meta<Collection>` are accepted.

#### Singleton attached classes

For `object O for C {}`, `C` remains an ordinary class object and type value.
No singleton-specific classifier is introduced. The general rule
`denote(C) = instances(C)` still applies. TDR-0104 establishes
`exactInstances(C) = { O }` and `subclasses(C) = ∅`, therefore
`instances(C) = { O }`.

This is a cardinality property of the nominal class, not a change to class
object denotation. Because an attached singleton class is non-inheritable, the
`Meta<C>` slice is extensionally singleton-valued: its only class-object
inhabitant is `C`. This does not introduce a new metatype constructor or make
`Meta<C>` intensionally identical to an exact-value type.

### 5. The protocol is `const native`, bound-preserving, and sealed

Every type-value protocol member is `const native`. Its static and runtime
implementations both come from `telos-type-meta`, which satisfies CONST-AGREEMENT
([TDR-0100](./0100-const-is-the-static-call-contract.md) §4). The members stay `native`
rather than `intrinsic`, because `intrinsic` members generate no runtime methods
([TDR-0089](./0089-intrinsic-is-a-first-class-implementation-keyword.md) §7).

- `testable` moves to `SubtypeOf<B>` and returns `Option<Testable<B>>`.
- `Testable<B>` gains `narrow(_ value: Any) -> Option<B>`, the evidence-producing form
  of `admits`.
- `apply` on `TypeForm<Arrow(P, R)>` returns `Any`. When the receiver's kind is
  statically known, the result has static type `R` after substitution. An ill-kinded
  application raises `KindError`.
- `domain` is removed. A type value's classifier is `TypeForm<t.kind>`.
- On `Behavior`, the protocol selectors `kind`, `shape`, `display`, `apply`,
  `constructor`, `testable`, `admits`, `narrow`, `isSubtype`, `isEquivalent`, `|`,
  `&`, `==`, and `hash` are sealed. A class-side declaration of one of them is
  `declaration.sealed-type-protocol`.

### 6. Positive runtime refinement intersects

`x is t` with `x : A` and `t : Testable<B>` refines the positive branch to `A & B`. The
negative branch refines nothing, because the runtime target may denote a proper
subtype of `B`.

### 7. Runtime `TypeShape` is closed

`TypeShape` loses `Parameter` and `Projection`. In static evaluation, `shape` on a
symbolic form stays residual until the form is concrete. Tooling that must inspect
symbolic structure does so through `TypingContext`, behind a capability.

## Consequences

- One judgment classifies every static entity, and one constructor-free rule elaborates
  every classifier. Data constructors are transparent without exception.
- The metaclass lattice is sound for generic classes and generic subclasses, and every
  class object is a testable type value, so `v is x.class` typechecks.
- Kinds of kind-polymorphic declarations (`Proxy`, `Const`, `Apply`) are closed data,
  observable at runtime.
- `const t = Int | String` is well-formed, and the static and runtime normalizers stay
  one implementation.
- Universe drops `Domain` from `universe.typing.domain` and from the prelude, and adds
  `BoundType` and `Meta`.
- The registry restates T0051, T0052, T0061–T0067, T0864–T0875 (vocabulary), T1080,
  T1086, and T1091, and adds T0068–T0069 and T1092–T1094.
- `.telosc` kind metadata loses the domain wrapper; the artifact format bump already
  planned by TDR-0095 covers it.

## Rejected alternatives

### Split semantic forms from descriptor values (`Forms(K)` versus `Values(TypeDescriptor<K>)`)

Rejected. The split makes `Domain` non-redundant, but it needs a static denotation of
descriptors anyway: classifying `v ⦂ Values(d)` and typing `x` in `<D: Domain, x: D>`
both require one, and TDR-0100 §9 U3 assumes one. Packs of forms would need their own
kind, which TDR-0095 retired. `Type == Kind::Type` breaks `let t: Type`,
`PositionalPack<Type>`, and `v is Type` unless an extra elaboration restores them, and
a `const` type alias stops being usable as a type. The gain is the absence of
`Type : Type`, a property Telos does not claim. The self-loop would also persist at the
value level, because `reify(TypeDescriptor<Type>) : TypeDescriptor<Type>`.

### Make `Kind::Arrow` produce only kinds, with a separate `StaticSignature`

Rejected. `domain(IsSubtype)` would have no home, and higher-order static parameters
whose result is a value (`Apply`, `Filter<P: Type -> Bool, *Ts>`) could no longer be
written. The bug that motivated it (`apply -> AnyForm`) is fixed by typing `apply` from
the arrow's result.

### Drop `BinderMode` from arrow parameters (`CompletePack<Domain>`)

Rejected. `kind(Tuple)`, `<F: (*Type) -> Type>`, and Record `Fields` need the mode, and
generic parameters have no labeled lane.

### A separate static type `Meta<C>` that is not the metaclass type

Rejected. It avoids the generic-class unsoundness only by leaving `x.class` untypable.
Reading class objects as their instance types fixes the lattice and keeps one type.

### A `FormMeta<K>` type for generic class objects

Rejected. Generic class objects are proper type values (§4), and the constructor is a
separate value.

### Rename `Testable` to `TypeTest`

Rejected. The name collides with `TypeTestPlan`, the Type Tests specification, and the
`type-test.*` diagnostics, and `Int : TypeTest<Number>` reads as if `Int` were a test.

### `intrinsic` protocol members

Rejected. `intrinsic` members have no runtime realization (TDR-0089 §7). `const native`
already provides one registered static implementation and one runtime implementation
with checked agreement.

### A `StaticValue` type for `TypeShape::Exact` and `Argument::Static`

Rejected. Staticness is a property of a construction
([TDR-0098](./0098-static-data-is-decided-per-value.md) §1), not of a value; a runtime
`3` equals a static `3`. The payloads stay `Any`, with the invariant that exact types
are formed only from static values.
