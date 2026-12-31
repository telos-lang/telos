# TDR-0096 — Types are lazily reified runtime values

- Proposed: 2026-10-30
- Ratified: 2026-10-30
- Status: Accepted
- Date: 2026-10-30
- Supersedes: none
- Amends: [TDR-0088](./0088-native-type-operations-use-closed-compiler-normalization.md) §9 (semantic type-level domains gain reified runtime values) and its "no second type solver" consequence (one shared algebra serves compiler, static evaluator, and runtime)
- Depends on: [TDR-0002](./0002-metaclass-tower-parallel-rule.md), [TDR-0009](./0009-tagged-value-enum.md), [TDR-0047](./0047-non-moving-mark-sweep-collector.md), [TDR-0054](./0054-class-declarations-join-the-binding-namespace.md), [TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md)
- Companion decisions: [TDR-0097](./0097-one-membership-kernel-and-runtime-type-values-in-is.md)
- Related specifications: [Type Values](../../spec/lang/typing/type-values.md), [Runtime Typing Reflection](../../spec/lang/reflection/runtime-typing.md), [`type.type-value`](../../spec/lang/typing/type/type.type-value.md), [Universe §13](../../spec/universe/README.md)
- Implementation draft: [Type values at runtime](../../implementation-spec/type-system-and-callables/type-values-runtime.md)

## Context

Telos already reifies nominal types by identity: `reify(Int) === Int`, because the class
object is its own type value ([`telos-core/src/typing/reify.rs`](../../../telos-core/src/typing/reify.rs)).
Every other form allocates an `Object::Typing` descriptor through a weak cache scoped to
one `TypingContext`. Identity is therefore not canonical per VM, and every non-nominal
type value costs an allocation.

The public facade is a set of empty marker classes (`AppliedType`, `UnionType`, …) and a
kind hierarchy (`KindDescriptor`, `AtomicKind`, `FunctionKind`, `class Type is AtomicKind`).
They have no protocol, cannot be matched exhaustively, and cannot take part in static
evaluation. `Any` and `Never` exist only as compiler-recognized names.

[TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md)
makes every type-level entity of kind `k` have a carrier `TypeForm<k>`. This decision
gives those carriers their runtime meaning.

## Decision

### 1. Proper types of type values

```telos
intrinsic type TypeForm<K: Kind>     // reified type-level entities of kind K (invariant in K)
intrinsic type AnyForm               // every reified type-level entity of any kind
type Type = TypeForm<Kind::Type>     // proper types as values
intrinsic type SubtypeOf<B: Type>    // reified proper types whose denotation is <: B (covariant)
intrinsic type Testable<B: Type>     // those that also carry complete runtime membership evidence
intrinsic type Any                   // semantic top
intrinsic type Never                 // semantic bottom
```

The subtype lattice is compiler-derived and sealed:

```text
exact(reify(C)) <: Meta(C) <: Testable<C> <: SubtypeOf<C> <: Type <: AnyForm <: Any
                                                            (C a non-generic class)
Testable<B> <: SubtypeOf<B>          SubtypeOf<A> <: SubtypeOf<B> iff A <: B
SubtypeOf<Any> ≡ Type                TypeForm<k> <: AnyForm
Meta(G) <: TypeForm<kind(G)>         (G a generic class)
```

### 2. Class objects are type values (DOM-META)

A class reference in value position has its metaclass as static type. By the parallel
metaclass rule, the inhabitants of `Meta(C)` are exactly the class objects of `C` and its
subclasses, a nominal slice of `SubtypeOf<C>`. Class ancestry is complete runtime
evidence, so `Meta(C) <: Testable<C>`. `reify(Int) === Int` is kept, and no second
runtime object exists for nominal types.

`Type` is a sealed intrinsic type, not a class. Its runtime membership is decided by the
membership kernel ([TDR-0097](./0097-one-membership-kernel-and-runtime-type-values-in-is.md)),
exactly as for `Any` and `Never`.

An object-attached class is an ordinary class object and participates in this
runtime type-value model. Its denotation may have one inhabitant without
changing its representation. The canonical object does not become a
static/reified type entity merely because its attached nominal class is
singleton-valued; TDR-0104 does not broaden `exact(v)` to arbitrary identity-
bearing runtime objects.

### 3. Static type-level expressions have exact singleton types (DOM-EXACT)

A static-evaluable expression whose domain is `Kind(k)` has its exact singleton as its
static type: `List<Int>` in value position has type `exact(List<Int>)`, and
`const t = Int | String` is usable as a type form in annotations. The rule applies only to
type-level entities. Ordinary runtime values keep T0259: no implicit promotion to static,
and no literal-type widening.

### 4. Runtime type values are closed

A runtime type value never contains a generic parameter, an unresolved projection, or
`Self`. Symbolic forms exist only inside static evaluation and residual semantics.

### 5. Representation: immediates, class objects, hash-consed overlays

- Nominal non-generic types are their class objects.
- Types known at compile time are immediate values: a `ValueTag::TypeForm` with a
  64-bit payload naming a VM-interned canonical type. They need no allocation and no
  tracing, because their metadata pool lives as long as its module.
- Types constructed at runtime (for example `a | b`, `List.apply(t)`) are heap
  descriptors, hash-consed through a weak intern table and traced normally.
- `==` is semantic identity, independent of representation: a fast path on equal id or
  object, otherwise canonical `Fingerprint128` with structural confirmation on a
  fingerprint collision. `hash` derives from the fingerprint and is stable across runs.

### 6. Materialization is lazy at three tiers

```text
static evaluation   StaticValueData::Type(TypeId)              (semantic, no VM)
materialization     TypeConstant(RuntimeTypeRef::Base{pool, node})
first execution     intern(pool, node) -> canonical id; the constant slot is patched
reflective demand   shape/display/attributes -> descriptor payload by id
```

Use-site laziness: `List<Int>.new()` in receiver position still sends to the origin class
and materializes nothing. A type value is materialized only when it escapes as a value.

### 7. The type-value protocol is one algebra with two evaluators

`TypeForm<K>` answers `kind`, `domain`, `shape`, `display`, `==`, and `hash`. `Type` adds
`isSubtype(of:)`, `isEquivalent(to:)`, `|`, `&`, and `testable -> Option<Testable<Any>>`.
`Testable<B>` adds `admits(_ value: Any) -> Bool`. Arrow-kinded forms add a kind-checked
`apply`. These are `native` methods whose semantics come from the shared type-algebra crate
(`telos-type-meta`). The static evaluator recognizes the same operations as `const native`
calls ([TDR-0100](./0100-const-is-the-static-call-contract.md)), so `const t = Int | String`
and a runtime `a | b` run one normalizer.

Construction from type values already held is capability-free, because it reveals nothing.
Observing private structure through `shape` still requires a `TypingContext` grant. This
amends the blanket `CONSTRUCT_TYPE_FORMS` requirement in
[Runtime Typing Reflection §3](../../spec/lang/reflection/runtime-typing.md).

The membership method is named `admits`, never `contains`, so `x in t` (collection
containment) can never become an uncertified alias of `is`.

### 8. `TypeShape` replaces the descriptor marker classes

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
    Parameter(_ parameter: TypeParameter)                                    // static only
    Projection(_ owner: Type, _ member: Symbol, _ arguments: PositionalPack<Argument>)  // static only
}

intrinsic data Argument {
    Static(_ value: Any)
    Dynamic
}
```

Kinds are reflected as `Kind` data values ([TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md)).
`KindDescriptor`, `AtomicKind`, `FunctionKind`, `class Type`, and the public marker classes
are retired. `TypeDescriptor` remains as the internal runtime class of heap overlay
descriptors.

### 9. Generic witnesses are explicit type-value parameters

[Type Tests §8.4](../../spec/lang/typing/type-tests.md) ("no global witness mandate") stays.
Generic code that needs a runtime type takes it as an explicit parameter:

```telos
check(_ t: Testable<Number>, _ v: Any) -> Bool { v is t }
```

A `reified` binder form is deferred. If adopted, it lowers to an explicit type-value
parameter and must preserve selector identity and override agreement.

### 10. Facade location

The foundational classifiers live in the new Universe package `universe.typing`
(Tier 0/1) and are exported by the prelude. `universe.reflection.typing` keeps
`TypingContext`, results, evidence, and capabilities.

## Consequences

- Type values are ordinary first-class values: bindable, passable, comparable,
  hashable, and usable as `Map` keys.
- Compile-time types cost no allocation as values. Allocation happens only for types
  built at runtime and for reflective payloads.
- The per-`TypingContext` descriptor cache is replaced by per-VM canonical interning.
- The runtime gains a `Value` tag (14), an intern table, and natives backed by the shared
  algebra. It does not gain a second solver.
- The reflection specification's descriptor families change; marker classes disappear
  from the public API.

## Rejected alternatives

### Heap descriptors for every type value

Rejected. Every type value would allocate, and identity would still need a fingerprint
comparison.

### Non-canonical heap descriptors compared by fingerprint

Rejected. Object identity diverges from semantic identity, and allocation remains.

### `class Type`, or a class per type-form family

Rejected. Classes cannot model the closed algebra of forms, and `Type` is not a subclass
of anything.

### Implicitly inferred generic witnesses

Rejected. Signatures would change when bodies change, breaking selector identity and
incremental stability.

### `reified` binders now

Deferred. They change the calling convention and override conformance, and `Dynamic`
callers cannot supply the witness.
