# TDR-0095 — `Domain` classifies static entities; kinds are intrinsic data; packs are values

- Proposed: 2026-10-30
- Ratified: 2026-10-30
- Status: Accepted
- Date: 2026-10-30
- Supersedes: [TDR — Type-level structure has distinct domains; compile-time values are typed values, not kinds](../retired/type-level-domains-and-typed-compile-time-parameters.md) (former TDR-0083); the `INC-P3-2` amendment note of [TDR-0090](./0090-structural-static-evaluation-packs-products-sums-and-binding-semantics.md)
- Amends: [TDR-0080](./0080-data-is-a-nominal-transparent-immutable-value-product.md) (one sanctioned canonicalizing intrinsic constructor); [TDR-0084](./0084-canonical-type-level-terms-and-inference-lifetimes.md), [TDR-0085](./0085-parameterized-type-members-and-symbolic-projections.md), [TDR-0087](./0087-structural-map-is-shape-preserving.md) (pack vocabulary)
- Depends on: [TDR-0002](./0002-metaclass-tower-parallel-rule.md), [TDR-0081](./0081-tuple-and-record-are-transparent-structural-value-products.md), [TDR-0089](./0089-intrinsic-is-a-first-class-implementation-keyword.md), [TDR-0090](./0090-structural-static-evaluation-packs-products-sums-and-binding-semantics.md)
- Companion decisions: [TDR-0096](./0096-types-are-lazily-reified-runtime-values.md), [TDR-0097](./0097-one-membership-kernel-and-runtime-type-values-in-is.md), [TDR-0098](./0098-static-data-is-decided-per-value.md)
- Related specifications: [Type-Level and Static Domains](../../spec/lang/typing/type-level-domains.md), [`type.kind`](../../spec/lang/typing/type/type.kind.md), [`type.static-value`](../../spec/lang/typing/type/type.static-value.md), [Generic Constraints](../../spec/lang/typing/generic-constraints.md), [Structural Products](../../spec/lang/product/recognized-products.md), [Universe](../../spec/universe/README.md)
- Implementation draft: [Domains, kinds, and packs](../../implementation-spec/type-system-and-callables/domains-kinds-and-packs.md)

## Context

Telos classifies static entities with three mechanisms that do not agree.

1. The semantic kind store mixes three different things in one enum
   ([`telos-semantic/src/types/kind.rs`](../../../telos-semantic/src/types/kind.rs)):
   true kinds (`Type`, `Arrow`), pack shapes (`TypePack`, `LabeledTypePack`,
   `CompleteTypePack`, `RecordRow`), and static value domains (`StaticDomain`).
   Arrow parameters are kinds, so `Vector<T, N: Int>` can only be described by
   treating static `Int` values as a pseudo-kind.
2. Registry law T0052 (`ProperTypeIsKindDomain`) states the conflation as a rule:
   `kind(42) == Int` and `kind(Int) == Type` use one function for two different
   relations.
3. Former TDR-0083 already split binder domains into `Kind(κ) | Const(τ)`, and the
   semantic core already carries that split as
   `StaticValueDomain { Kind(KindId), ValueType(TypeId) }`
   ([`telos-semantic/src/static_domain.rs`](../../../telos-semantic/src/static_domain.rs)).
   The split is invisible at source level, and arrow kinds do not use it.

Packs carry the same inconsistency. TDR-0090 originally ruled a public cutover from
`TypePack`/`LabeledTypePack`/`CompleteTypePack` to `PositionalPack<Type>`/
`LabeledPack<Type>`/`CompletePack<Type>`. The `INC-P3-2` note then preserved the C3
kinded pack domains next to first-class `Pack`. The reason was that types were not
values. Once types are values ([TDR-0096](./0096-types-are-lazily-reified-runtime-values.md)),
a pack of types *is* a `PositionalPack<Type>` value, and two canonical forms for one
inhabitant set violate TL-CANONICAL.

Finally, the builtin classifiers `Type`, `Never`, and `Dynamic` are resolved by
spelling in the annotation resolver, which [Universe §18](../../spec/universe/README.md)
prohibits ("Name-based builtin identity"). The Universe facade declares
`class Type is AtomicKind`, which no coherent reading of the type system supports.

## Decision

### 1. One classifier: `Domain`

Every well-formed static entity inhabits exactly one canonical **domain**. Domains,
kinds, and arrow parameters are ordinary intrinsic data declared by Universe:

```telos
intrinsic data Domain {
    Values(_ type: Type)
    Kind(_ kind: Kind)
}

intrinsic data Kind {
    Type
    Arrow(_ parameters: PositionalPack<Parameter>, _ result: Domain)
    Row(_ field: Domain)
}

intrinsic data Parameter(_ mode: BinderMode, _ element: Domain)

intrinsic data BinderMode { Single  Positional  Labeled  Complete  Fields }
```

The judgment `e ⦂ δ` reads "`e` inhabits domain `δ`":

```text
e ⦂ Domain::Values(T)   iff   staticValue(e) and e ∈ T
e ⦂ Domain::Kind(k)     iff   typeLevel(e)   and kind(e) = k
```

Thus `domain(42) = Values(Int)`, `domain(Int) = Kind(Type)`, and
`domain(List) = Kind(Arrow([Parameter(Single, Kind(Type))], Kind(Type)))`.
A proper type is not a kind. T0052 is restated accordingly
([`type.kind`](../../spec/lang/typing/type/type.kind.md)).

### 2. The carrier law closes the tower: `Type : Type`

Every domain has a carrier, the proper type of its reified inhabitants:

```telos
type Carrier<D: Domain>: Type = match D {
    Domain::Values(t) => t
    Domain::Kind(k)   => TypeForm<k>
}

type Type = TypeForm<Kind::Type>
```

`TypeForm<K>` is the intrinsic proper type of reified type-level entities of kind `K`
([TDR-0096](./0096-types-are-lazily-reified-runtime-values.md)). `Type`, `Kind`, and
`Domain` are therefore proper types whose own domain is `Kind(Type)`, and nothing
stands above them. The tower closes the way the metaclass tower closes
([TDR-0002](./0002-metaclass-tower-parallel-rule.md)).

`Type : Type` makes Girard/Hurkens-style terms expressible. Static evaluation runs
every computation under evaluator frames and a budget, so such a term ends as
`BudgetExceeded`, a diagnosed static failure. Runtime type safety is preserved.
Telos never claimed logical consistency of its static language.

### 3. `Domain::Values` canonicalizes (DOM-ETA)

`Values(TypeForm<k>)` and `Kind(k)` have the same inhabitants. The intrinsic
`Domain::Values` constructor is therefore canonicalizing: it constructs `Kind(k)` when
its argument normalizes to `TypeForm<k>`, and it residualizes while its argument is
symbolic. A matched `Values(t)` never has `t = TypeForm<_>`.

This is the one sanctioned non-transparent construction under
[TDR-0080](./0080-data-is-a-nominal-transparent-immutable-value-product.md). It is
justified because canonical identity (TL-CANONICAL) outranks constructor transparency,
and it is confined to an `intrinsic` Universe declaration. User `data` constructors
remain transparent.

Refined or existential carriers (`SubtypeOf<B>`, `Testable<B>`, `AnyForm`) are rejected
in binder-classifier position (`domain.refined-carrier-binder`), with a fix-it to the
canonical `where` form, so one generic contract never has two canonical signatures.

### 4. Arrow kinds range over domains

Arrow parameters and results are domains, so value parameters and non-`Type` results
are ordinary arrow components:

```text
kind(Vector)    = Arrow([Single Kind(Type), Single Values(Int)], Kind(Type))
kind(IsSubtype) = Arrow([Single Kind(Type), Single Kind(Type)], Values(Bool))
kind(Tuple)     = Arrow([Complete Kind(Type)], Kind(Type))
kind(Record)    = Arrow([Fields Kind(Type)], Kind(Type))
```

TL-RESULT-DOMAIN stops being a special case: a `type` declaration's result domain is the
result component of its arrow kind.

### 5. Packs are values

A prefixed binder captures a pack **value** whose element domain is the classifier:

| Binder | Element domain | Binder domain |
|---|---|---|
| `*Ts` / `*Ts: Type` | `Kind(Type)` | `Values(PositionalPack<Type>)` |
| `*Ns: Int` | `Values(Int)` | `Values(PositionalPack<Int>)` |
| `**Ls: Type` | `Kind(Type)` | `Values(LabeledPack<Type>)` |
| `***Es` | `Kind(Type)` | `Values(CompletePack<Type>)` |
| `**Fs` in Record grammar | `Kind(Type)` | `Kind(Row(Kind(Type)))` |

`<*Ts: Int>` means each element of `Ts` is a static `Int`; `<*Ts: Type>` means each
element is a proper type. `BinderMode` still records how application arguments are
collected (`F<*Ts>` versus `F<P>` with one pack argument).

The public C3 pack domains `TypePack`, `LabeledTypePack`, and `CompleteTypePack` are
retired from the surface. This restores TDR-0090's original public cutover and
supersedes its `INC-P3-2` note. What TL-DOMAIN-SEPARATION protected survives as a
*type versus value* rule: the proper type `Pack<Int, String>` (whose inhabitants are
value packs) is distinct from the static value `Pack(Int, String)`, whose static type is
below `PositionalPack<Type>`. Internal TypePack nodes remain a legitimate optimized
representation of static packs of types.

### 6. Rows remain a kind

`Kind::Row` stays a kind. Row polymorphism, presence, and open tails are owned by the
row solver; making rows values would force a runtime representation of open tails.
`RecordFields` is retired; `Record<**Fs>` binds `**Fs ⦂ Kind(Row(Kind(Type)))`. Public
unordered reflection still uses `UnorderedShape` (TL-ROW-PUBLIC).

### 7. Classifier elaboration

A **classifier position** is the right side of `:` on a generic binder, a `where X: …`
kind constraint, or a `type` declaration's result annotation. The compiler statically
evaluates the classifier expression and lifts it by its static type:

```text
elab(e) = e                 if e : Domain
          Domain::Kind(e)   if e : Kind
          Domain::Values(e) if e : Type   (then DOM-ETA)
          error             otherwise
```

In classifier position `->` builds `Kind::Arrow` over domains; everywhere else it builds
a callable type. Unannotated binders default to `Kind(Type)`.

Retired spellings are rejected with fix-its: `<*Ts: PositionalTypePack>`, `TypePack`,
`LabeledTypePack`, `CompleteTypePack` (`domain.retired-pack-kind`) and `RecordFields`
(`domain.retired-row-kind`). A classifier with provably no static inhabitants, such as
`<xs: List<Int>>`, is `domain.no-static-inhabitants`.

### 8. Kind polymorphism is explicit, rank-1, and first-order

Kind and domain variables are ordinary static parameters. A binder list is a
**telescope**: each classifier is elaborated in the scope of the earlier binders. Only
binders of domain `Values(Kind)`, `Values(Domain)`, or `Kind(Type)` may appear in later
classifiers.

```telos
type Const<K: Kind, A: Type, B: K>: Type = A
type Apply<D: Domain, R: Domain, F: (D) -> R, X: D>: R = F<X>
data Proxy<K: Kind, T: K>
```

There is no implicit kind generalization and no higher-rank kind quantification.
Kind inference is first-order unification over canonical `Kind`/`Domain` data terms.

### 9. Domain compatibility

```text
fits(a, Values(T))  iff  a ∈ T            (static membership)
fits(a, Kind(k))    iff  kind(a) ≡ k      (canonical equality; no subkinding)
```

Arrow kinds compare by canonical equality (invariant parameters and results).

### 10. `Dynamic` is a canonical boundary term, not a type

Universe declares `intrinsic data Boundary { Dynamic }`, and the prelude exports
`Dynamic` as `Boundary::Dynamic`. Type-position grammar admits it as a checking boundary,
and generic application admits it as an argument. It is never a `Type` value, so a
runtime `x is t` with `t` bound to `Dynamic` is ill-typed by construction.

### 11. Builtin classifiers have canonical identity

`Any`, `Never`, `Type`, `Kind`, `Domain`, and `Dynamic` resolve to their canonical
Universe declarations through ordinary linked lookup. Spelling-based recognition in the
annotation resolver and static-domain resolver is removed.

### 12. Carried forward from former TDR-0083

- Ordered labeled packs and Record rows remain distinct: label order is semantic in
  packs and not in rows.
- A type constructor such as `Option : Type -> Type` is not a proper type until
  applied; `Map<F>` takes `F` of kind `Type -> Type`.
- `I: Int` classifies a static `Int` value; `Int` is not a kind.
- Binder `:` classifies a domain. It never states trait conformance, which remains `|=`.
- This decision does not by itself oblige every declaration category to accept value
  parameters.

## Consequences

- One classifier term per domain: domains, kinds, and arrow parameters are matchable,
  statically evaluable data with the same identity in the compiler, metadata, and
  runtime.
- `KindData` shrinks to `Type | Row | Arrow` over domains. `StaticDomain`, the three
  pack kinds, and `RecordRow`-as-kind leave the kind store. Static value domains become
  `Values(T)`.
- Static pack algorithms (`for t in Ts`, rest slicing, views) work identically for packs
  of integers and packs of types.
- Kind-polymorphic utilities (`Const`, `Apply`, `Proxy`) are expressible without new
  syntax.
- Every Universe facade that bounded binders with `CompleteTypePack`, `TypePack`, or
  `RecordFields` drops the bound.
- `.telosc` kind metadata changes shape, so the artifact format version is bumped.

## Rejected alternatives

### Stratified universes (`Type₀ : Type₁ : …`)

Rejected. Universe levels would leak into every reflective signature, for a logical
consistency property Telos does not claim. The budget already turns paradoxes into
diagnosed failures.

### `Type` as a kind only, never reified

Rejected because types must be first-class values ([TDR-0096](./0096-types-are-lazily-reified-runtime-values.md)).

### Keep pack kinds (`Kind::Pack`)

Rejected. Once types are values, `Kind(Pack(Positional, Kind(Type)))` and
`Values(PositionalPack<Type>)` have the same inhabitants, so two canonical forms would
exist and the C3/C4 APIs would stay duplicated.

### Rows as `Values(UnorderedShape)`

Deferred. `UnorderedShape` is a reflection view, not the row solver's identity.

### Reject `Values(TypeForm<k>)` or keep a second equivalence

Rejected. A partial constructor makes generic `Values(T)` fail at specialization. A
second equivalence relation splits structural equality from semantic equivalence and
breaks memo keys.

### Implicit kind generalization; higher-rank kinds; variance-aware arrow kinds

Deferred. Implicit generalization changes canonical signatures when bodies change.
Higher-rank kinds turn `Kind` into binders inside data. Variance-aware arrows add a
subsumption relation to kind checking without a demonstrated use.

### A distinct kind-arrow token (`=>`, `~>`)

Rejected. Classifier positions are grammatically fixed, so the positional reading of
`->` is unambiguous, and existing Universe source already reads correctly.

### `Dynamic` as a `Type`

Rejected because `Dynamic` is not a set of inhabitants ([Type Tests §17.2](../../spec/lang/typing/type-tests.md)).
