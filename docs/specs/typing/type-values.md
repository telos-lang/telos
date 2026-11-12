# Type Values

**Status:** Normative  
**Semantic ownership:** reified type values; the proper types `TypeForm<K>`, `AnyForm`,
`Type`, `SubtypeOf<B>`, `Testable<B>`, `Meta<C>`, `Any`, and `Never`; class objects as
type values; the `TypeTest<B>` trait capability; the type-value protocol and its sealed selectors; `TypeShape` and
`Argument`; type-value identity and hashing; type-valued expressions; and generic
witnesses.

**Decisions:** [TDR-0095](../../decisions/accepted/0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md),
[TDR-0096](../../decisions/accepted/0096-types-are-lazily-reified-runtime-values.md),
[TDR-0097](../../decisions/accepted/0097-one-membership-kernel-and-runtime-type-values-in-is.md),
[TDR-0101](../../decisions/accepted/0101-classifiers-are-proper-types.md),
[TDR-0103](../../decisions/accepted/0103-compiler-owned-type-tests-retain-testable-refinement.md).
**Registry:** [`type.type-value`](type/type.type-value.md).

Classifiers and kinds are owned by [Type-Level and Static Domains](../type-level-domains.md).
Membership tests are owned by [Type Tests](type-tests.md). Capability-scoped metadata
queries are owned by [Runtime Typing Reflection](runtime-reflection.md).

## 1. Types are values

Every type-level entity of kind `k` has a runtime value of the proper type `TypeForm<k>`.
Proper types are values of `Type = TypeForm<Kind::Type>`.

```telos
let t = List<Int>                // t : exact(List<Int>)
let ts = [Int, String, Bool]     // a sequence of Type values
let k = t.kind                   // Kind::Type
```

Type values are ordinary first-class values: they can be bound, passed, returned,
compared, hashed, and used as collection keys.

## 2. The proper types of type values

Universe declares them in `universe.type.type`:

```telos
intrinsic type TypeForm<K: Kind>
intrinsic type AnyForm
type Type = TypeForm<Kind::Type>
intrinsic type SubtypeOf<B: Type>
intrinsic type Testable<B: Type>
intrinsic type Meta<C: Type>
intrinsic type Any
intrinsic type Never
```

These bodyless intrinsic declarations supply canonical type classifiers. Their
source declaration identities and generic signatures remain available to type
formation, but the declarations do not create runtime classes or constructors.
`Any` and `Never` retain their compiler-defined top and bottom behavior.

| Type | Inhabitants |
|---|---|
| `TypeForm<K>` | reified type-level entities of kind `K`; invariant in `K` |
| `AnyForm` | every reified type-level entity of any kind |
| `Type` | reified proper types |
| `SubtypeOf<B>` | reified proper types whose denotation is a subtype of `B`; covariant in `B` |
| `Testable<B>` | those inhabitants of `SubtypeOf<B>` that carry complete runtime membership evidence |
| `Meta<C>` | class objects `k` with `instances(k) <: C`; for a class `C`, the metaclass type of `C` |
| `Any` | every value |
| `Never` | no value |

`Testable<B>` is evidence and a refinement on the represented type value. It confirms
that the represented type denotes a subtype of `B` and has a complete, total runtime
membership procedure. It is not a second semantic descriptor whose identity differs from
the represented type. Acquiring or reusing a membership plan does not change type identity.

`TypeTest<B>` is a distinct trait capability, not a proper type and not an element of the
type-value subtype lattice. It describes a concrete representation that can participate in
the canonical membership kernel. The canonical conformance is:

```telos
trait TypeTest<B> {
    admits(_ value: Any) -> Bool
    narrow(_ value: Any) -> Option<B>
}

Testable<B> |= TypeTest<B>
```

The conformance carries no separate membership relation: any `TypeTest` operation delegates
to the same certified membership plans and evaluator used by `is`, `Testable.admits`, and
`Testable.narrow`. A trait application such as `TypeTest<B>` is not a parameter, field, or
`Option` type because Telos does not currently provide existential trait values. Generic
code that needs the concrete capability writes `where T |= TypeTest<B>`.

The subtype lattice is compiler-derived and sealed:

```text
exact(reify(C)) <: Meta<C> <: Testable<C> <: SubtypeOf<C> <: Type <: AnyForm <: Any
                                                    (C any class, generic or not)
Testable<B> <: SubtypeOf<B>          SubtypeOf<A> <: SubtypeOf<B> iff A <: B
SubtypeOf<Any> ≡ Type                TypeForm<k> <: AnyForm
Meta<A> <: Meta<B> iff A <: B
```

None of these is a class. Runtime membership in them is decided by the membership kernel
([Type Tests](type-tests.md)).

## 3. Class objects are type values

A class object `k`, read as a type value, denotes `instances(k)`: the proper type of the
instances of `k`'s class and its subclasses. For a non-generic class this is the class
itself, so `reify(Int) === Int`: the class object is its own type value. For a generic
origin `G` it is the union of every application `G<…>`.

A class reference in value position has the static type `exact(k) <: Meta<C>`. Under the
parallel metaclass rule the inhabitants of `Meta<C>` are the class objects of `C` and its
subclasses, generic or not, and class ancestry is complete runtime evidence for
`instances(k)`. Therefore `Meta<C> <: Testable<C>` for every class `C`. For a receiver
`x : A`, `x.class` has static type `Meta<A>`.

```telos
let c: Meta<Shape> = config.shapeClass
if item is c {
    item.draw()                  // item : Shape
}

let k = item.class               // k : Meta<Shape>, possibly a generic origin
if other is k { … }              // tests instances(k)
```

For an object-attached class `C`, this class-object rule still applies: `C` is
an ordinary runtime type value denoting `instances(C)`. Because `C` is
non-inheritable and has one canonical instance `O`, that denotation contains
only `O`. The named form exposes `C` as a binding; the unnamed form exposes the
same class object through `O.class`. This singleton denotation does not make
`O` a static value or an `exact(O)` type.
The declaration/cardinality contract is owned by [Object Declarations](../objects/object-declarations.md).

### 3.1 Generic constructors

The constructor of a generic class `G` is a distinct type-level entity
`G ⦂ TypeForm<kind(G)>`, and its reified value is not the class object. A class name in
value position denotes the class object
([TDR-0054](../../decisions/accepted/0054-class-declarations-join-the-binding-namespace.md)).
The constructor value appears:

- where the expected type is an arrow `TypeForm<k>`:
  `let f: TypeForm<Type -> Type> = List`, or `Pack(List, Option)` checked against
  `PositionalPack<TypeForm<Type -> Type>>`;
- through the sealed accessor `constructor` (§6).

Type positions are unaffected: `Map<List>` passes the constructor. Consequently
`List.kind` is `Kind::Type`, because the class object denotes `instances(List)`, while
`List.constructor.kind` is `Type -> Type`. A static `value is List` remains a kind error
([Type Tests §4.2](type-tests.md)), because the static spelling names the constructor.

## 4. Type-valued expressions

A static-evaluable expression classified by `TypeForm<k>` has its exact singleton as its
static type (DOM-EXACT). `List<Int>` in value position has type `exact(List<Int>)`. A
`const` binding of a type value is usable as a type form in annotations:

```telos
const Key = Symbol | String
let index: Map<Key, Int> = Map()
```

The formatter prefers `type Key = Symbol | String`; the two spellings are semantically
identical.

The rule covers type-level entities only. Ordinary runtime values are never promoted to
static values (T0259), and literal types are not widened.

A runtime type value is accepted only as the right side of `is` and in `match` type patterns
([Type Tests](type-tests.md)). It is never accepted in an annotation: `let y: t` with a
runtime `t` is invalid.

## 5. Closedness and special forms

A runtime type value is closed. It never contains a generic parameter, an unresolved
projection, or `Self`; those forms exist only in static evaluation and residual semantics.

| Form | Reified value | Static type of the value |
|---|---|---|
| `Any` | intrinsic descriptor | `exact(Any) <: Testable<Any>`; `admits` is constant `true` |
| `Never` | intrinsic descriptor | `exact(Never) <: Testable<Never>`; `admits` is constant `false` |
| `Unit` | `Tuple<>` value | `exact(Unit)` |
| `A \| B`, `A & B` | normalized union/intersection | `exact(A \| B)` |
| `exact(v)` | exact descriptor | `exact(exact(v))` |
| `Self` | resolved before reification | — |
| generic parameters, projections | never at runtime | — |
| `Dynamic` | **not a type value** | `exact(Boundary::Dynamic)`, a `Boundary` |

## 6. The type-value protocol

```telos
impl<K: Kind> TypeForm<K> {
    const native kind -> Kind
    const native shape -> TypeShape
    const native display -> String
    const native ==(_ other: AnyForm) -> Bool
    const native hash -> Int
}

impl Type {
    const native isSubtype(of _ other: Type) -> Bool
    const native isEquivalent(to _ other: Type) -> Bool
    const native |(_ other: Type) -> Type
    const native &(_ other: Type) -> Type
}

impl<B: Type> SubtypeOf<B> {
    const native testable -> Option<Testable<B>>
}

impl<B: Type> Testable<B> {
    const native admits(_ value: Any) -> Bool
    const native narrow(_ value: Any) -> Option<B>
}

impl<C: Type> Meta<C> {
    const native constructor -> AnyForm
}
```

An arrow-kinded type value `TypeForm<Arrow(P, R)>` also provides
`const native apply(*_ arguments: Any) -> Any`. When the receiver's kind is statically
known, the result has static type `R` after the bound-level substitution of
[Type-Level and Static Domains §5.4](../type-level-domains.md). An ill-kinded application
raises `KindError`. A type value's classifier is `TypeForm<t.kind>`.

`constructor` returns the declaration-level form of a class object: the class object
itself for a non-generic class, and the constructor value of §3.1 for a generic origin.
For an exact class object its static type is `TypeForm<kind(G)>`.

Rules:

1. **One algebra.** Union and intersection normalization, subtype and equivalence decisions
   on closed forms, and testability classification come from the shared type-algebra
   implementation used by the compiler and the static evaluator. Every protocol member is
   `const native`, so the static evaluator runs the same operations
   ([Static Evaluation](../static-evaluation.md)), and `const t = Int | String` and a
   runtime `a | b` normalize identically (CONST-AGREEMENT). The members are `native`, not
   `intrinsic`, because they execute at runtime
   ([TDR-0089](../../decisions/accepted/0089-intrinsic-is-a-first-class-implementation-keyword.md) §7).
2. **Construction is capability-free.** Building `a | b`, `a & b`, or an application from type
   values already held reveals nothing and needs no capability.
3. **Observation is gated.** `shape` on a type whose structure is not visible to the caller
   returns only what the caller's access permits. Inspecting private structure requires a
   `TypingContext` grant ([Runtime Typing Reflection](runtime-reflection.md)). Observation
   authority is checked for each request. Interning, memoization, or an earlier observation
   under stronger authority must not cause a later observation under weaker authority to
   expose additional structure. Cached state is never itself authority.
4. **`admits`, not `contains`.** `x in t` is collection containment and never a type test.
5. **`display` is not identity.** Display strings never decide identity or relations.
6. **Sealed selectors.** On `Behavior`, the protocol selectors `kind`, `shape`, `display`,
   `apply`, `constructor`, `testable`, `admits`, `narrow`, `isSubtype`, `isEquivalent`,
   `|`, `&`, `==`, and `hash` are sealed. A class-side declaration of one of them is
   `declaration.sealed-type-protocol`, so no class object can shadow the shared algebra.

## 7. `TypeShape` and `Argument`

`shape` returns a one-level structural view of a closed form. Recursive positions hold
`Type` references and are never expanded ([Static Evaluation §11](../static-evaluation.md)).

```telos
intrinsic data TypeShape {
    Top
    Bottom
    Nominal(_ declaration: DeclarationRef)
    Applied(_ origin: AnyForm, _ arguments: PositionalPack<Argument>)
    Union(_ members: PositionalPack<Type>)
    Intersection(_ members: PositionalPack<Type>)
    Exact(_ value: Any)
    Product(_ shape: ProductShape)
    Callable(_ signature: CallableShape)
}

intrinsic data Argument {
    Static(_ value: Any)
    Dynamic
}
```

`TypeShape` has only closed cases. In static evaluation, `shape` on a symbolic form (a
generic parameter, an unresolved projection) stays residual until the form is concrete.
Tooling that must inspect symbolic structure does so through `TypingContext`, behind a
capability ([Runtime Typing Reflection](runtime-reflection.md)). `Applied` carries one
`Argument` per arrow parameter, after `BinderMode` collection; whether an argument is a
type-level entity or a static value follows from the origin's kind.
`Argument::Dynamic` records a `Dynamic` generic argument. Kinds are reflected as `Kind`
data values. A class object's shape is `Nominal` of its declaration.

`TypeShape` is an authority-filtered observation of canonical type structure, not the
canonical internal structure itself. Callers holding the same type value may receive
different permitted observations when their reflection authority differs, while both
observations still denote the same semantic type. An implementation may cache an internal
canonical shape skeleton, but every public `TypeShape` result must be projected through
the current caller or context authority.

Possessing a reified type value proves only possession of that semantic type value. It
does not grant private reflection authority over the declaration or structure from which
the value was formed. Membership evidence carried by `Testable<B>` authorizes its
certified membership operation; it does not authorize inspection of private structure.
Thus `t.admits(v)` may be available while `t.shape` remains redacted.

## 8. Identity and hashing

`==` on type values is semantic type identity (T1082), independent of representation.
`hash` is derived from the canonical type fingerprint and is stable across runs and
processes of one artifact set. A type value's object identity (`===`) is not semantic
identity, except that a non-generic nominal type value *is* its class object.
Type identity, hashing, kind, subtyping, equivalence, and membership are independent of
the `TypingContext` used to observe the value. Authority controls which metadata may be
returned; it does not create a different semantic type.

## 9. Materialization

A type value is materialized only when a type expression escapes as a value. A type used
only as a send receiver (`List<Int>()`) or in an annotation materializes nothing.
Representation (immediate, class object, or descriptor), interning, and caching are not
observable beyond the identity and hashing rules of §8.

## 10. Generic witnesses

A generic parameter `T: Type` does not oblige the runtime to carry a descriptor
([Type Tests §8.4](type-tests.md)). Generic code that needs a runtime type takes it as an
explicit parameter:

```telos
check(_ t: Testable<Number>, _ v: Any) -> Bool { v is t }
```

An API that needs a concrete representation-level membership capability may quantify the
representation and require trait evidence:

```telos
fn admits<T, B>(_ test: T, _ value: Any) -> Bool
    where T |= TypeTest<B>
{
    test.admits(value)
}
```

This does not make `TypeTest<B>` a first-class parameter type. The source `is` operator's
runtime right side remains a value statically typed as `Testable<B>`; the trait is used for
generic capability constraints.

A `reified` binder form is deferred. If adopted, it lowers to an explicit type-value
parameter and preserves selector identity and override agreement.

## 11. Universe layout

| Module | Declarations |
|---|---|
| `universe.type.domain` | `Kind`, `Parameter`, `BinderMode`, `BoundType` |
| `universe.type.type` | `TypeForm`, `AnyForm`, `Type`, `SubtypeOf`, `Testable`, `Meta`, `Any`, `Never`, `TypeTest` trait, protocol |
| `universe.type.boundary` | `Boundary` (`Dynamic`) |
| `universe.type.shape` | `TypeShape`, `Argument`, callable type shapes |
| `universe.reflect` | `TypingContext`, results, evidence, capabilities, and runtime metadata |

The prelude exports `Type`, `Kind`, `Any`, `Never`, `Dynamic`, `SubtypeOf`, `Testable`,
`TypeTest`, and `Meta`.

## 12. Invariants

| Invariant | Rule |
|---|---|
| **DOM-META** | A class object denotes `instances(k)`, and `Meta<C> <: Testable<C> <: SubtypeOf<C>` for every class `C`, generic or not. |
| **TYPETEST-CAPABILITY** | `TypeTest<B>` is a trait capability, not a proper type; `Testable<B> |= TypeTest<B>` is the canonical conformance. |
| **TYPETEST-NO-EXISTENTIAL** | `TypeTest<B>` is not used as an annotation or value type until existential trait values are specified. |
| **DOM-CONSTRUCTOR** | A generic constructor's value is distinct from its class object and is reached by expected type or `constructor`. |
| **RT-SEALED-PROTOCOL** | Class objects cannot redeclare type-value protocol selectors. |
| **DOM-EXACT** | A static-evaluable type-level expression has its exact singleton as its static type. |
| **RT-TYPE-IDENTITY** | Runtime `==` on type values is semantic identity, independent of representation. |
| **RT-TYPE-CLOSED** | Runtime type values contain no parameters, projections, or `Self`. |
| **RT-ONE-ALGEBRA** | Runtime type construction and relations use the same normalizer as the compiler. |
| **RT-OBSERVATION-AUTHORITY** | Caching or interning a type value cannot grant observation authority. Each authority-sensitive observation is filtered for the current caller/context; a result computed under stronger authority cannot be reused unfiltered under weaker authority. |
| **RT-IDENTITY-AUTHORITY-INDEPENDENT** | Type identity, hashing, kind, subtype/equivalence, and membership do not depend on reflection authority; only protected observations do. |
| **RT-NO-ANNOTATION** | Runtime type values never appear in annotations. |
