# Reified types and total reflection

Status: ratified within the future proposal, revised 2026-11-06. Closes G1 within the
proposal. It proposes reified generics as a future replacement for the erased
generics described in `docs/specs`.

Every runtime value knows its complete type: type arguments, exact variant,
callable signature. Every runtime type question is answered by the same
subtype relation the checker uses, and never answers "unknown".

## The model

- **REIFY-EXACT.** Every runtime value `v` has an exact reified type,
  `TypeDescriptor.of(v)`. It is *ground*: the head with every type argument
  present, no free type variables, and never `Dynamic`.
  - For a `data` sum value it includes the exact variant, as in
    `Option<Int>::Some`.
  - It is never a singleton: `TypeDescriptor.of(3)` is `Int`. Singleton
    membership is a `==` test.
- **REIFY-CONSTRUCTION.** An instance's type arguments are fixed at
  construction, using the instantiation the checker resolved, explicit or
  inferred. They never change afterwards. A `None` built where
  `Option<Int>` is expected records `Option<Int>::None`.
- **REIFY-EXACT-RECOVERABLE.** Every runtime value whose semantic type is
  reified carries or reaches enough canonical runtime metadata to recover its
  exact ground type without consulting the static reference through which the
  value is viewed. Representation is category-specific: runtime class or
  specialization descriptor, data/variant specialization, shared generic
  environment, immediate-tag metadata, or another equivalent canonical form.
- **REIFY-NO-UNIVERSAL-WORD.** Reified generics do not require one dedicated
  machine word on every generic value.
- **REIFY-SHARED-SPECIALIZATION.** Values of one exact specialization may share
  an interned specialization descriptor/environment.
- **REIFY-IMMEDIATE-SPECIALIZATION.** Immediate and nullary generic values
  preserve their exact specialization without heap allocation merely because
  they are generic.
- **REIFY-CALLABLE.** Functions, closures, bound methods, families and
  `Proceed` carry their callable type, generic parameters included. A family's
  type may be a route set ([route-sets.md](route-sets.md)); a closure's never is.
- **REIFY-FRAME.** A generic method's frame carries its type arguments. Inside
  the body, each type parameter has a ground descriptor:
  `TypeDescriptor.reflect<T>()`.
- **REIFY-EXISTENTIAL.** An `any Tr` value is the underlying value. Its
  reified type is that value's type; packing adds nothing.
- **REIFY-INTERNED.** Canonical semantic type nodes are hash-consed within an
  owning runtime type arena and may be addressed by compact `TypeId` handles.
  A handle is meaningful only with its owner and is never rebound to another
  semantic type while any live value, frame, descriptor or cache can observe
  it. Materialized `TypeDescriptor` values denote those semantic nodes;
  wrapper/allocation identity is not type identity. Semantic equivalence
  remains the shared type relation (DESC-INTERN-REPRESENTATION,
  DESC-EQUIVALENCE-SEMANTIC,
  [descriptor-canonicalization.md](descriptor-canonicalization.md)).


## Runtime type identity and lifetime

- **REIFY-ID-OWNER.** Every runtime `TypeId` belongs to an explicit canonical
  type arena. A raw numeric identifier is not portable or meaningful without
  that owner.
- **REIFY-ID-NO-REUSE.** While a type handle is reachable from a live value,
  frame, descriptor, dispatch product or cache, its arena never rebinds it to a
  different semantic type.
- **REIFY-DESCRIPTOR-WEAK.** Materialized descriptor wrappers may be weakly
  cached, recreated or pre-materialized. Wrapper lifetime is not semantic type
  lifetime.
- **REIFY-INTERNER-BOUNDED.** Runtime-created canonical type nodes are governed
  by managed resource policy. Unreferenced nodes/wrappers may be reclaimed;
  a resource ceiling fails through managed resource exhaustion rather than
  creating a process-global unbounded interner.
- **REIFY-RELATION-CACHE.** Subtype/membership memoization is sparse, bounded
  and evictable. A query may keep a local visited-pair set for termination or
  coinduction; an optional shared hot cache changes only cost.
- **REIFY-RELATION-WORLD.** A cached relation result that depends on effective
  behavior, route sets or conditional applicability is world-scoped/guarded.
  Authority-sensitive results also include their viewer under VIEW-KEY.

## Descriptors

```telos
/// A reified type. Ground for runtime values; `Parameter` appears only inside
/// generic signatures and declarations.
intrinsic data TypeDescriptor {
  Applied(_ head: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)
  Variant(_ sum: TypeDescriptor, _ selector: Selector)
  Existential(_ trait: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)  // any Tr
  Tuple(_ elements: PositionalPack<TypeDescriptor>)
  Record(_ row: RecordRowDescriptor)
  Callable(_ signature: CallableSignature)
  Routes(_ arms: PositionalPack<CallableSignature>)   // two or more arms (ROUTE-DESC-ONE)
  Intersection(_ members: PositionalPack<TypeDescriptor>)   // two or more canonical members
  Surface(_ surface: SurfaceDescriptor)
  Generated(_ identity: GeneratedTypeIdentity, _ surface: SurfaceDescriptor)
  Union(_ members: PositionalPack<TypeDescriptor>)
  Singleton(_ value: Any)                    // admitted canonical static values only
  Meta(_ instance: TypeDescriptor)
  Parameter(_ parameter: ParameterIdentity)
  Top                                         // Any
  Bottom                                      // Never
}

impl TypeDescriptor {
  /// Exact reified type of a value. Total.
  native Self.of(_ value: Any) -> TypeDescriptor
  /// Descriptor of a type in scope, including the current frame's type parameters. Total.
  native Self.reflect<T>() -> TypeDescriptor
  /// The checker's subtype relation as seen from `Public` (VIEW-SITES). Total on descriptors that exist
  /// (REIFY-DECIDABLE); forming a type past the depth limit fails earlier (REIFY-LIMIT).
  native <:(_ other: TypeDescriptor) -> Bool
  /// Subtype test as seen from `viewer`. The viewer matters only through non-public entries
  /// (VIEW-ACCESS-ONLY), and a viewer the caller has no authority over gives `Public` (REFL-VIEWER).
  native isSubtype(of other: TypeDescriptor, viewedFrom viewer: Module) -> Bool
  /// Behavioral surface as seen from `viewer` (SURF-ACCESS-RELATIVE). Total on ground descriptors.
  native surface(viewedFrom viewer: Module) -> SurfaceDescriptor
}
```

Canonical descriptor formation is specified by
[descriptor-canonicalization.md](descriptor-canonicalization.md).

- **REIFY-CANONICAL-CONSTRUCTION.** No subsystem directly allocates a raw
  composite descriptor node, including `Union`, `Intersection`, `Callable`,
  `Routes`, `Surface`, `Generated`, or `Singleton`. Compiler semantics,
  runtime reification, reflection, artifact loading, and VM generic
  instantiation all use the canonical descriptor factory/type-algebra
  authority before interning.
- **REIFY-ROUTES-ADMITTED.** A ground `TypeDescriptor::Routes` that is
  published to executable/runtime reflection exists only for a route set that
  has passed ROUTE-RELATION-BUDGET / ROUTE-ADMISSION-LIMIT. Declaration,
  link/load, artifact loading, and runtime synthesis validate before the
  canonical `Routes` node becomes observable. Admission-budget exhaustion is
  therefore a construction/publication failure, not a later `<:` result.
- `Singleton` is restricted by `DESC-SINGLETON-*`; the conceptual field type
  does not admit arbitrary runtime values.

- **PROXY-GENERATED-TYPE.** `GeneratedTypeIdentity` is an opaque, runtime-created canonical identity; clients cannot construct or use it to recover the target. `Generated` descriptors are constructed only through the canonical descriptor factory. A generated proxy has an opaque canonical generated identity and safe stub surface. Equivalent synthesis inputs share a type; target object identity is excluded. The generated descriptor is a subtype of its promised protocol, not the target's nominal type. Its identity participates in canonical descriptor construction and world-safe caches.

`TypeConstructor` is the interned handle of a nominal declaration (a class,
`data` type or trait), together with its declared parameters, their variance
and their bounds.

- **REIFY-TOP.** `TypeDescriptor.reflect<Any>() == TypeDescriptor::Top`.
- **REIFY-BOTTOM.** `TypeDescriptor.reflect<Never>() == TypeDescriptor::Bottom`. This
  describes `Never` and doesn't define it (NEVER-NOT-ALIAS,
  [type-forms.md](type-forms.md)).

## One relation

- **REIFY-ONE-RELATION.** Runtime subtyping is the checker's subtype relation.
  That covers declared variance, rows, surfaces, unions, existentials,
  callable types and exact variants. There is one implementation, shared by
  the semantic crate and VM. Implementations may memoize canonical type-handle
  pairs under REIFY-RELATION-CACHE; viewer-dependent answers use VIEW-KEY and
  behavior-dependent answers use REIFY-RELATION-WORLD. Cache presence or
  eviction never changes the relation. An answer reached while a recursive
  assumption is open is never published to a shared cache
  (DERIVE-SCC-ATOMIC's rule, applied here).
- **REIFY-DECIDABLE.** On ground, normalized, regular descriptors, `<:` is
  total and decidable, given these restrictions:
  - generic routes compare with equivalent bounds (ROUTE-EQUAL-BOUNDS);
  - executable/reflected route-set descriptors have passed
    REIFY-ROUTES-ADMITTED;
  - recursive protocols are regular and compare coinductively
    (PROT-REGULAR, PROT-COINDUCTIVE);
  - inheritance is non-expansive (CLASS-NON-EXPANSIVE);
  - partial type-level operators are discharged by `where` clauses
    (TYPE-PARTIAL-DISCHARGED).

  Over symbolic types the static relation is three-valued: proven, refuted or stuck. This is a
  hypothesis, not a proof. Unions, intersections and rows have no argument yet, and the
  decidability probes (DC series, [probe 11](../probes/11-decidability.md)) gate it.
- **CLASS-NON-EXPANSIVE.** Inheritance and `impl` tables are checked at declaration. A class
  whose supertype arguments grow through the inheritance graph, as in
  `class C<T> is D<List<T>>` with `class D<U> is C<…U…>`, is rejected. With variance and several
  instantiations of one trait per class, expansive tables make nominal subtyping undecidable.
- **TYPE-PARTIAL-DISCHARGED.** A type-level operator that is partial over abstract arguments,
  such as `ResultFor` or `<S as Applies<…>>::Route`, may be named only where a `where` clause
  proves it defined. A frame therefore never meets a type-level failure at runtime.
- **REIFY-LIMIT.** Polymorphic recursion still type-checks, but a reified type can grow without
  bound at runtime. Forming a descriptor deeper than the limit raises
  `ResourceExhausted::TypeDepth` at construction or frame entry. `<:` stays total because it
  only sees descriptors that already exist.
- **REIFY-TYPETEST.** `v is T` holds exactly when `TypeDescriptor.of(v) <: T`.
  The answer is always yes or no.
  - A `List<Int>` against `List<Number>` is decided by `List`'s declared
    variance.
  - A protocol test `v is P` is `of(v).surface(viewedFrom: here) <: P`, where `here` is the
    module containing the test (VIEW-SITES).
- **REFL-TOTAL.** On ground descriptors that exist, every reflective query
  (`of`, `reflect`, `<:`, `surface`, member lookup) returns a plain value.
  There are no `Unknown`, `Unavailable` or `Blocked` outcomes.
  REIFY-LIMIT, REIFY-INTERNER-BOUNDED and REIFY-ROUTES-ADMITTED reject
  unpublishable descriptors before such a query can observe them.
  `TypingContext` and `TypingResult` remain only for tooling queries over
  non-ground or unresolved source types.
- **REFL-NO-UNWRAP.** Totality has one deliberate exception. Reflection on a
  proxy sees its exact generated identity and safe stubs, never its
  target, interceptor or continuation captures; a capability exposes only its authorized surface
  ([typed-interception.md](typed-interception.md)). Without it, total
  reflection would defeat attenuation.
- Descriptor types are defined in [reflection.md](reflection.md).

## Boundary consequences

- **REIFY-ENTRY-SUBST.** A Dynamic send's entry check substitutes the
  receiver's reified type arguments and the route's type arguments into the
  declared parameter types before testing. Suppose `dyn` holds a `List<Int>`:
  `dyn.add("x")` checks `"x"` against `Int` and raises `TypeError`.
- **VALUE-TYPE-STABLE.** A value's contents always conform to its reified
  type. Typed references are checked statically, Dynamic references at entry
  by REIFY-ENTRY-SUBST, and construction by REIFY-CONSTRUCTION. So one check
  where a value crosses into typed code is enough: no checking wrappers, and
  no deferred re-checks.
- **REIFY-CLASS-CHANGE.** `Object#class=(_)` is removed from the public
  surface. It is available only under tooling and debug authority, and even
  there it is allowed only when the new reified type is a subtype of the old
  one; otherwise it raises `TypeError`. Without this guard,
  VALUE-TYPE-STABLE, surface-typed references and inline caches would break.
  The VM also moves proto objects between synthesized classes, under the same
  subtype guard (PROTO-MONOTONE, [proto.md](../proto/proto.md)). So a proto
  object's reified type can change over time, but only to a subtype.
- **Conversion is explicit.** A `List<Any>` that happens to hold only `Int`s
  is not a `List<Int>`. Use a checked conversion such as
  `List<Int>.from(_:)`. Nothing is re-typed implicitly.


## Cost and representation freedom

- Exact runtime type recovery is required (REIFY-EXACT-RECOVERABLE); a
  universal per-value `TypeId` field is not.
- Generic specialization metadata should be shared when possible. A runtime
  representation stores a specialization descriptor/environment only where a
  value category needs one.
- Immediate and nullary generic representations remain legal when they retain
  exact specialization (REIFY-IMMEDIATE-SPECIALIZATION).
- Dispatch caches use exact dispatch/type identity however represented.
  Ordinary non-conditional entries should key on behavior/class when exact
  specialization is irrelevant; guarded behavior includes exact receiver type
  (COND-CACHE-EXACT).
- Relation caches follow REIFY-RELATION-CACHE and REIFY-RELATION-WORLD.

Before freezing the runtime ABI, validate exact recovery for at least a nullary
generic value such as `Option<Int>::None`, a payload variant, a generic
Object instance, a closure/bound method with reified parameters, and a
runtime-created structural type. The semantic requirement is exact recovery,
not a prescribed object word.
