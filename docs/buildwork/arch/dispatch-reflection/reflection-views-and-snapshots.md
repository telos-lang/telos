# Reflection Views and Snapshot Backing

**Status:** Proposed architecture specification; the packet proposes a public logical-view model for adoption by the normative owners.
**Builds on:** `reflection.md`, `reflection-authority.md`, `reified-types.md`, `methods.md`, `families.md`, `route-sets.md`, `typed-interception.md`, `descriptor-canonicalization.md`.
**Purpose:** Define immutable reflection-view types, backing lifetimes, allocation expectations, and snapshot safety.

## 1. Principle

A reflective API may expose a logical sequence without allocating a Telos `List`, `PositionalPack`, or other materialized collection for every query. The semantic requirement is immutable observable sequence behavior, not a particular heap layout.

This packet proposes **named native primitive reflection-view types** as the public model. They are opaque immutable handles whose object/wrapper identity is not semantic. The runtime may represent a view inline or as `(backing, start, length)` and may elide wrapper allocation entirely where the ABI permits.

## 2. Proposed public view family

The Universe exposes the following reflection-only sequence handles (or source declarations exactly equivalent in semantics):

```telos
native primitive class RouteArmView is Object {
  native count -> Int
  native at(_ index: Int) -> RouteArmDescriptor
}

native primitive class DynamicMethodView is Object {
  native count -> Int
  native at(_ index: Int) -> DynamicMethod
}

native primitive class TypeArgumentView is Object {
  native count -> Int
  native at(_ index: Int) -> TypeDescriptor
}

native primitive class TypeDescriptorView is Object {
  native count -> Int
  native at(_ index: Int) -> TypeDescriptor
}

native primitive class CallableSignatureView is Object {
  native count -> Int
  native at(_ index: Int) -> CallableSignature
}

native primitive class SurfaceEntryView is Object {
  native count -> Int
  native at(_ index: Int) -> SurfaceEntry
}

native primitive class RestSurfaceEntryView is Object {
  native count -> Int
  native at(_ index: Int) -> RestSurfaceEntry
}

native primitive class RouteOriginView is Object {
  native count -> Int
  native at(_ index: Int) -> Option<CallableOriginDescriptor>
}
```

These names intentionally distinguish the semantic role of otherwise similarly shaped sequences. `TypeArgumentView` means a fixed generic-argument vector; `TypeDescriptorView` means an arbitrary descriptor vector. Implementations may share one internal representation.

### 2.1 View semantics

All view types obey:

- fixed `count` for the lifetime of the view;
- deterministic canonical/snapshot order defined by the owning API;
- bounds-checked indexing under ordinary Telos rules;
- no mutation operations;
- no promise that wrapper identity is stable or meaningful;
- iteration/materialization helpers may be layered on later without changing the backing contract.

A view can be user-nameable as a return/parameter type without granting construction authority over its backing.

## 3. APIs migrated to views

At minimum the refined API uses views for:

```text
RouteSetDescriptor.arms        -> RouteArmView
DynamicRoute.methods           -> DynamicMethodView
SurfaceDescriptor.entries      -> SurfaceEntryView
SurfaceDescriptor.restEntries  -> RestSurfaceEntryView
CallKeyDescriptor.typeArguments -> TypeArgumentView
Invocation.typeArguments       -> TypeArgumentView
DynamicRoute fixed argument descriptors -> TypeDescriptorView
TypeDescriptor::Routes arm signatures -> CallableSignatureView
SurfaceEntry.origins           -> RouteOriginView
```

`Invocation.arguments` remains statically typed as `Arm::Arguments`; its runtime representation may nevertheless be a checked nonallocating projection over the active argument window.

## 4. Two backing lifetime classes

### 4.1 Canonical semantic/type backing

Examples include `TypeDescriptor`, `CallableSignature`, `CallKeyDescriptor`, `RouteArmDescriptor`, `RouteSetDescriptor`, surface-entry projections, and canonical generic/type argument vectors. These may point into canonical descriptor/interner/artifact metadata.

### 4.2 Executable snapshot backing

`Method`, `DynamicMethod`, `DynamicRoute`, `MethodTable`, `MethodFamily`, and `BoundMethodFamily` refer to a particular executable snapshot. Any returned view over those values must be backed by a pinned immutable `DispatchWorld`, an immutable route slice, or equivalent compact frozen state.

Publication must never invalidate a previously returned executable reflection view.

## 5. Frozen executable reflection versus live proceed

```text
Method / DynamicRoute
    frozen executable snapshot

Proceed
    fixed typed authority + fresh world capture per call
```

A later compatible world may affect `proceed()` while leaving a previously acquired `DynamicRoute` and its `methods` view unchanged.

## 6. Allocation rules

A conforming implementation should permit these operations to be allocation-free when backing already exists:

- read a route-set arm count/index;
- enumerate canonical surface entries;
- enumerate a dynamic route's captured methods;
- read fixed type arguments;
- read runtime argument type descriptors from an existing call window;
- query already-interned descriptor fields.

The language does not promise that every first query allocates nothing: descriptor materialization, cache population, world pinning, or explicit conversion to ordinary collections may allocate.

Explicit materialization into `List`, `Pack`, `Map`, copied snapshot, or serialization has normal allocation semantics.

## 7. Interception escape and promotion

A frame-backed argument/proceed projection that escapes must be promoted/copied/rooted before the source frame becomes invalid. Promotion does not freeze the current dispatch world and does not make proceed one-shot.

`Invocation.message` remains a lazy projection and may allocate only when requested.

Runtime-native state holding guest values across guest re-entry must remain GC-rooted until durable ownership is established.

## 8. Authority safety

Backing storage is not authority. Privileged caches may be shared internally only if the public projection filters all authority-sensitive facts at observation time.

In particular, shared backing must not leak inaccessible selectors, hidden arm counts, private callable origins, private method identity, proxy targets/interceptors, or continuation internals.

Viewer-sensitive provenance is **not part of canonical route-contract descriptor identity**. It is exposed through viewer-scoped observation such as `SurfaceEntry.origins`.

## 9. Descriptor identity versus view identity

Canonical descriptor semantic identity is determined by canonical semantic structure, never by a particular view wrapper address. `RouteSetDescriptor` equality/hashing is elementwise over its canonical arm sequence; the `RouteArmView` wrapper identity is excluded.

Two `DynamicRoute` values may expose equal route descriptors while referring to different frozen executable worlds.

## 10. Artifact rules

Portable artifacts may persist stable semantic data sufficient to reconstruct canonical descriptors and routes. They must not persist live view pointers, `DispatchWorld` addresses, reflection-wrapper identity, frame windows, continuation captures, GC handles, or other process-local backing identities.

## 11. Cost model

```text
view count/index               O(1)
route-arm enumeration          O(n) without O(n) language allocation
surface traversal              O(n) without O(n) language allocation
nonescaping interception       zero mandatory heap allocations
escape promotion               proportional to durable captured state
```

## 12. Invariants

| ID | Requirement |
|---|---|
| REFL-VIEW-NAMED | public reflection collections use named immutable native primitive view types. |
| REFL-VIEW-IMMUTABLE | view contents and count are immutable for the lifetime of the view. |
| REFL-VIEW-ALLOC-OPTIONAL | returning/enumerating a logical view does not require per-query language collection allocation. |
| REFL-VIEW-NO-IDENTITY | wrapper identity is not semantic and must not define descriptor equality. |
| REFL-VIEW-CANONICAL-BACKING | semantic/type views may use canonical interned/artifact backing. |
| REFL-VIEW-WORLD-BACKING | executable views use pinned/frozen executable backing or an equivalent compact snapshot. |
| REFL-WORLD-FROZEN | acquired executable reflection remains stable across later world publication. |
| REFL-WORLD-NO-DANGLING | publication cannot invalidate a returned executable reflection view. |
| REFL-VIEW-AUTHORITY | shared backing never grants stronger reflection authority. |
| REFL-ORIGIN-NONCANONICAL | viewer-sensitive callable provenance is not embedded in canonical route-contract identity. |
| REFL-ARGUMENT-WINDOW | invocation arguments may project an existing evaluated argument window without a pack allocation. |
| REFL-MESSAGE-LAZY | typed interception does not eagerly materialize `Message`. |
| REFL-ESCAPE-PROMOTE | escaping frame-backed reflection/capability state is promoted safely. |
| ART-NO-RUNTIME-VIEWS | portable artifacts never serialize live view/world/frame pointers or materialized reflection wrappers. |
