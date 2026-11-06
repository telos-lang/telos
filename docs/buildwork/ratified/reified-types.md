# Reified types and total reflection

Status: ratified within the future proposal on 2026-11-04. Closes G1 within the
proposal. It proposes reified generics as a future replacement for the erased
generics described in `docs/specs`.

Every runtime value knows its complete type: type arguments, exact case,
callable signature. Every runtime type question is answered by the same
subtype relation the checker uses, and never answers "unknown".

## The model

- **REIFY-EXACT.** Every runtime value `v` has an exact reified type,
  `TypeDescriptor.of(v)`. It is *ground*: the head with every type argument
  present, no free type variables, and never `Dynamic`.
  - For a `data` sum value it includes the exact case, as in
    `Option<Int>::Some`.
  - It is never a singleton: `TypeDescriptor.of(3)` is `Int`. Singleton
    membership is a `==` test.
- **REIFY-CONSTRUCTION.** An instance's type arguments are fixed at
  construction, using the instantiation the checker resolved, explicit or
  inferred. They never change afterwards. A `None` built where
  `Option<Int>` is expected records `Option<Int>::None`.
- **REIFY-CALLABLE.** Functions, closures, bound methods, families and
  `Proceed` carry their callable type, generic parameters included. A family's
  type may be a route set ([route-sets.md](route-sets.md)); a closure's never is.
- **REIFY-FRAME.** A generic method's frame carries its type arguments. Inside
  the body, each type parameter has a ground descriptor:
  `TypeDescriptor.reflect<T>()`.
- **REIFY-EXISTENTIAL.** An `any Tr` value is the underlying value. Its
  reified type is that value's type; packing adds nothing.
- **REIFY-INTERNED.** Descriptors are hash-consed, so `==` on descriptors is
  identity, and each descriptor has a stable `TypeId`.

## Descriptors

```telos
/// A reified type. Ground for runtime values; `Parameter` appears only inside
/// generic signatures and declarations.
intrinsic data TypeDescriptor {
  Applied(_ head: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)
  Case(_ sum: TypeDescriptor, _ name: Symbol)
  Existential(_ trait: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)  // any Tr
  Tuple(_ elements: PositionalPack<TypeDescriptor>)
  Record(_ row: RecordRowDescriptor)
  Callable(_ signature: CallableSignature)
  Routes(_ arms: PositionalPack<CallableSignature>)   // two or more arms (ROUTE-DESC-ONE)
  Intersection(_ members: PositionalPack<TypeDescriptor>)   // two or more members, normalized
  Surface(_ surface: SurfaceDescriptor)
  Union(_ members: PositionalPack<TypeDescriptor>)
  Singleton(_ value: Any)                    // static type-level values, such as selector singletons
  Meta(_ instance: TypeDescriptor)
  Parameter(_ parameter: TypeParameterDescriptor)
  Top                                         // Any
  Bottom                                      // Never
}

impl TypeDescriptor {
  /// Exact reified type of a value. Total.
  native Self.of(_ value: Any) -> TypeDescriptor
  /// Descriptor of a type in scope, including the current frame's type parameters. Total.
  native Self.reflect<T>() -> TypeDescriptor
  /// The checker's subtype relation (REIFY-ONE-RELATION). Total and decidable.
  native <:(_ other: TypeDescriptor) -> Bool
  /// Behavioral surface as seen from `viewer` (SURF-ACCESS-RELATIVE). Total on ground descriptors.
  native surface(viewedFrom viewer: Module) -> SurfaceDescriptor
}
```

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
  callable types and exact cases. There is one implementation, shared by the
  semantic crate and the VM. Results are memoized per pair of `TypeId`s.
- **REIFY-TYPETEST.** `v is T` holds exactly when `TypeDescriptor.of(v) <: T`.
  The answer is always yes or no.
  - A `List<Int>` against `List<Number>` is decided by `List`'s declared
    variance.
  - A protocol test `v is P` is `of(v).surface(viewedFrom: here) <: P`.
- **REFL-TOTAL.** On ground descriptors, every reflective query (`of`,
  `reflect`, `<:`, `surface`, member lookup) returns a plain value. There are
  no `Unknown`, `Unavailable` or `Blocked` outcomes. `TypingContext` and
  `TypingResult` stay only for tooling queries over non-ground or unresolved
  source types.
- **REFL-NO-UNWRAP.** Totality has one deliberate exception. Reflection on a
  proxy or capability sees only its surface type and its stubs, never its
  target, interceptor or continuation captures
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

## Cost

- A generic instance stores one extra word: its interned type-argument `TypeId`.
  A non-generic instance's type is its class, so it stores nothing extra.
- Inline caches for generic receivers key on the `TypeId`. For non-generic
  receivers the class is the `TypeId`.
- `<:` and membership results are memoized per `TypeId` pair.
