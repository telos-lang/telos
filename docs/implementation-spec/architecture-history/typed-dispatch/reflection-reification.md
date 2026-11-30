# Reflection and reification architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative typed-dispatch architecture for Telos NEXT**, established 2026-11-16.

This document specifies how the semantic/type/behavior kernels are projected
into runtime reflection without creating a second ontology or imposing eager
heap allocation. Public descriptor cases and callable reflection APIs remain
owned by the accepted reflection and dispatch specifications.

Related owners:

- `../../lang/reflection/runtime-typing.md`
- `../../lang/typing/type-values.md`
- `../../lang/dispatch/callable-reflection.md`
- `../../lang/dispatch/authority.md`
- `../../lang/dispatch/representation.md`
- `semantic-kernel.md`
- `behavior-kernel.md`
- `worlds-authority.md`

## 1. Reification is semantic recovery

**Semantic reification** means recovering the canonical semantic facts needed
at runtime.

It does not mean "allocate a `TypeDescriptor` object".

Conceptually:

```text
runtime value
    ↓ trusted category-specific recovery
canonical semantic type identity
    ├─ membership/subtype query
    ├─ dispatch specialization
    ├─ cache key
    └─ reflection projection → TypeDescriptor when requested
```

Normal dispatch therefore stops at canonical semantic identity unless a public
reflection value is actually observed.

- **ARCH-REIFY-SEMANTIC-FIRST.** Runtime type recovery yields canonical semantic
  identity before any optional public descriptor materialization.
- **ARCH-REIFY-NO-MANDATORY-OBJECT.** Reification does not require allocating a
  uniform heap object for every runtime type observation.
- **ARCH-REIFY-NO-CLASS-GUESS.** Runtime semantic type identity is never
  reconstructed by guessing generic or structural information from a class
  display/name.

## 2. Runtime value categories converge on one identity

Physical recovery may vary by runtime representation.

Examples include:

```text
ordinary object      → class identity + exact specialization metadata
immediate value      → immediate/tag semantic type
data value           → declaration + specialization metadata
exact sum variant    → sum specialization + exact variant identity
closure/callable     → concrete callable contract metadata
generated proxy      → canonical generated type identity
```

Every path must converge to a semantic identity accepted by the shared type
kernel before subtype/membership semantics are queried.

- **ARCH-REIFY-CATEGORY-ADAPTERS.** Value-category adapters may differ
  physically but terminate in the same semantic type store/relation.
- **ARCH-REIFY-EXACT-GENERICS.** Generic arguments required by runtime type
  identity are retained explicitly; they are not reverse-inferred from erased
  class identity.
- **ARCH-REIFY-VARIANT-EXACT.** Exact variant identity remains recoverable where
  the accepted type system distinguishes exact variants.

## 3. Type value, runtime class and TypeDescriptor stay distinct

The runtime architecture preserves the accepted distinction:

```text
value.class          live behavior/class observation
value : T            semantic typing judgment
Type value           first-class kinded type-level value
TypeDescriptor       reflection data describing a semantic type
```

These can share canonical semantic handles internally without becoming the same
Telos-level value category.

`Dynamic` remains the explicit `Boundary::Dynamic` boundary and does not gain a
fabricated ground `TypeDescriptor` case merely for implementation symmetry.

- **ARCH-REFL-PROJECTION-NOT-ONTOLOGY.** TypeDescriptor is a projection of
  canonical semantic state, not the semantic type store itself.
- **ARCH-REFL-CLASS-NOT-TYPE.** Runtime class identity is not substituted for
  semantic type identity.
- **ARCH-REFL-DYNAMIC-NO-FABRICATION.** The reflection layer follows the
  accepted fail-closed descriptor algebra and does not invent a Dynamic type
  descriptor.

## 4. Descriptor projection

A descriptor projection is formed from canonical semantic state using the
source-owned `TypeDescriptor` algebra.

Conceptually:

```text
project_descriptor(type_id, reflection_context)
    ↓
read canonical type node
    ↓
project source-owned descriptor variant
    ↓
recursively project referenced semantic identities as views/values
```

The projection must preserve the accepted normalized semantic representation.
It must not parse display text or walk runtime class names.

A descriptor wrapper/reference may be recreated after cache eviction. Internal
algorithms therefore cannot depend on wrapper allocation identity.

- **ARCH-DESCRIPTOR-FROM-SEMANTICS.** Descriptor variants are projected from
  canonical semantic nodes/identities.
- **ARCH-DESCRIPTOR-WRAPPER-NONIDENTITY.** Allocation/recreation identity of a
  descriptor representation is not semantic type identity.
- **ARCH-DESCRIPTOR-NO-PARSEBACK.** Reflection never reconstructs semantic
  identity by reparsing formatted type names.

## 5. Fail-closed ground reflection

`TypeDescriptor.of(value)` only describes runtime forms for which the accepted
source-owned descriptor algebra has a canonical representation.

If a runtime-special form is not representable under that algebra, the
specified boundary fails closed. The implementation must not fabricate an
approximate descriptor that happens to have a similar class or surface.

Likewise, runtime descriptors used for executable route selection must already
describe admitted ground semantic facts.

- **ARCH-REFL-FAIL-CLOSED.** Missing canonical descriptor representation is a
  boundary failure, not permission to approximate.
- **ARCH-REFL-GROUND-EXECUTABLE.** Descriptor facts consumed by executable
  runtime membership/route selection correspond to admitted ground semantic
  facts.
- **ARCH-REFL-NO-UNKNOWN-RUNTIME-TYPE.** The runtime type relation does not gain
  an `Unknown` semantic result to accommodate an unsupported descriptor form.

## 6. Reflection values may be views

Public reflection values have the observable value/identity semantics defined
by their owning source specifications. Those semantics do not require every
implementation to eagerly copy immutable backing tables.

Permitted representations include, where observably equivalent:

```text
small immediate descriptor value
thin handle into immutable semantic arena
immutable slice/pack view over stable metadata
copy-on-materialize native data
weakly cached descriptor wrapper
frozen world-backed MethodTable/SurfaceDescriptor view
```

A view must keep its backing semantic/world data alive for its observable
lifetime and must not expose mutation through aliases.

- **ARCH-REFL-VIEW-PERMITTED.** Immutable arena/world-backed views may implement
  reflection values when they preserve the owning public value semantics.
- **ARCH-REFL-VIEW-LIFETIME.** A non-owning reflected view retains/roots its
  backing immutable state for as long as the view can be observed.
- **ARCH-REFL-VIEW-NO-MUTATION.** View representation cannot expose mutable
  internal tables as public reflection state.
- **ARCH-REFL-MATERIALIZE-ON-DEMAND.** Heap materialization may be deferred until
  escape, storage, identity/value observation, API conversion or another
  semantic requirement actually needs it.

## 7. TypeDescriptor packs and nested metadata

Recursive descriptor structures frequently expose immutable packs:

```text
Applied.arguments
Tuple.elements
Routes.arms
Intersection.members
Union.members
generic parameter/bound packs
```

These packs may be compact immutable views over canonical arena records rather
than separately allocated list objects, provided their Telos-visible pack
semantics are preserved.

No hot dispatch path should have to allocate nested descriptor packs merely to
obtain `TypeId`-level information.

- **ARCH-REFL-PACK-VIEW.** Immutable reflection packs may be backed by stable
  slices/views of canonical metadata.
- **ARCH-REFL-NESTED-LAZY.** Nested descriptor projection may be lazy when
  laziness is not observable through value semantics.
- **ARCH-REFL-HOT-NO-DESCRIPTOR-PACK.** Type membership/dispatch uses semantic
  handles directly and does not materialize descriptor packs as an
  intermediate representation.

## 8. SurfaceDescriptor is a viewer/world projection

A structural surface descriptor is derived from:

```text
semantic type/behavior identity
+ viewer
+ captured behavior world when effective behavior is observed
```

The resulting descriptor is a frozen observation. Later world publication does
not mutate an already-observed surface value.

A newly requested surface may differ in a later compatible world while the
underlying type identity remains the same.

- **ARCH-SURFACE-REFL-SNAPSHOT.** A materialized/reflected SurfaceDescriptor
  records one viewer/world observation and never mutates in place after
  publication changes.
- **ARCH-SURFACE-REFL-IDENTITY-INDEPENDENT.** Different effective surface
  snapshots do not manufacture different nominal type identity.
- **ARCH-SURFACE-REFL-VIEWER-EXPLICIT.** Non-public surface observation is
  projected under the operation's authorized viewer; privileged cached rows
  are not reused as weaker-view permission.

## 9. MethodTable and DynamicRoute snapshots

Callable reflection separates descriptive contracts from executable
capabilities.

`MethodTable` is immutable descriptive metadata for one behavior snapshot.
`DynamicRoute` pairs one frozen descriptive route snapshot with the logical
arm records needed to resolve within that snapshot; its selections are
MethodSelectionDescriptor/MethodResolution data, not executable Methods.

Their resolution functions call the shared generic/route kernel.

They may internally retain compact references to immutable world records rather
than copying every arm descriptor eagerly.

- **ARCH-METHOD-TABLE-SNAPSHOT.** MethodTable contents are frozen to the
  represented behavior view/snapshot.
- **ARCH-DYNAMIC-ROUTE-SHARED-KERNEL.** DynamicRoute fixed/dynamic resolution
  reuses the ordinary route selection/inference authorities.
- **ARCH-REFL-CONTRACT-NOT-CAPABILITY.** MethodDescriptor/MethodTable/
  RouteDescriptor observation does not become executable implementation
  authority.
- **ARCH-REFL-LOGICAL-NOT-PHYSICAL.** Reflected methods/arms refer to logical
  declaration/generated-arm identities, never route heads or shared machine
  trampolines.

## 10. Executable Method handles

`DynamicMethod` and typed `Method` are not metadata values. They are
identity-bearing exact implementation capabilities.

Their public descriptor projection may be immutable data, but the capability
retains hidden implementation state, authority provenance and lifetime roots
needed for exact invocation.

Reflection must never expose that hidden authority merely because it can
describe the method.

- **ARCH-METHOD-CAPABILITY-SEPARATE.** Exact Method state and MethodDescriptor
  state are separate runtime categories even when they share logical arm
  metadata.
- **ARCH-METHOD-PROVENANCE-HIDDEN.** Capability authority/lifetime internals are
  not fields of public method descriptors.
- **ARCH-METHOD-DESCRIPTOR-NO-RECONSTRUCT.** Reconstructing/equating a
  MethodDescriptor cannot forge the corresponding DynamicMethod.
- **ARCH-ACQUIRED-EXACT-SELECTOR.** The hidden state of each acquired exact
  Method retains the authorized exact selector specialization separately
  from any broader symbolic rest declaration route. Invocation checks both.

## 11. Generated type reflection

A generated proxy type reifies as the accepted
`TypeDescriptor::Generated(identity, surface)`.

The generated identity comes from the semantic synthesis recipe, not the target
object, interceptor object, capability authority token or current world ID.

The exposed surface is the safe generated surface. Reflection cannot unwrap
the hidden target/handler from the generated descriptor.

- **ARCH-GENERATED-REFL-RECIPE.** Generated descriptor identity is derived from
  canonical generation semantics.
- **ARCH-GENERATED-REFL-NO-INSTANCE.** Per-instance target/handler/authority
  identity is excluded from shared generated type identity.
- **ARCH-GENERATED-REFL-NO-UNWRAP.** Descriptor/surface reflection exposes
  generated behavior only.

## 12. Authority-aware projection

Canonical semantic identity can be shared globally while descriptive
observation remains authority-relative.

The safe architecture is:

```text
canonical identity / immutable world facts
        ↓
authorize viewer/projection request
        ↓
construct/filter visible reflection view
```

not:

```text
privileged descriptor cache
        ↓
return same privileged object to everyone
```

Classification facts that the language declares global remain global.
Structure that the language declares private/opaque is filtered by projection,
not by inventing viewer-specific type identity.

- **ARCH-REFL-AUTH-AFTER-IDENTITY.** Authority gates observation after semantic
  identity is established.
- **ARCH-REFL-NO-VIEWER-TYPE-FORK.** Private structural visibility does not
  create viewer-specific type identities.
- **ARCH-REFL-CACHE-PROJECTION-SAFE.** Reflection caches either include the
  visibility/authority distinction or cache only authority-neutral backing
  facts and filter on access.

## 13. Cache policy

Descriptor and reflection caches are bounded accelerators.

Permitted arrangements include:

```text
TypeId -> weak TypeDescriptor wrapper
(TypeId, viewer, world) -> SurfaceDescriptor view
(world, behavior identity) -> MethodTable backing view
semantic metadata node -> immutable nested pack view
```

Keys may collapse context only after proving the projected answer independent
of that context.

Eviction may recreate wrappers/views. It cannot change semantic identity or
answers.

- **ARCH-REFL-CACHE-NONSEMANTIC.** Cache retention/eviction changes cost only.
- **ARCH-REFL-CACHE-CONTEXT.** Viewer/world-sensitive projection caches guard
  every context distinction that can affect their contents.
- **ARCH-REFL-CACHE-WEAK-OK.** Weak/recreated descriptor wrappers are permitted
  when public value semantics remain unchanged.

## 14. Artifact boundary

Portable artifacts persist semantic type graphs and reflection-relevant
declaration metadata under the `.telosc` owner.

They do not persist runtime descriptor wrapper objects, Method capabilities,
world handles or cache identities.

After relocation:

```text
portable semantic graph
    ↓ canonical semantic identities in receiving process
    ↓
reflection projection on demand
```

- **ARCH-REFL-ARTIFACT-SEMANTIC.** Artifact relocation reconstructs semantic
  identities first; reflection values are projected from those identities.
- **ARCH-REFL-NO-WRAPPER-PERSISTENCE.** Descriptor/materialized wrapper
  identity is never part of portable artifact identity.

## 15. Required implementation interfaces

Physical APIs are implementation-defined, but a conforming system needs
equivalents of:

```text
runtime_type_of(value) -> canonical semantic type identity
project_type_descriptor(type, reflection_context)
project_surface(type/behavior, viewer, world)
project_method_table(behavior, viewer, world/snapshot)
project_route_descriptor(logical arm)
acquire_method(descriptor, authority/context) -> DynamicMethod | error
retain_reflection_backing(view) -> lifetime root/lease
```

`runtime_type_of` and semantic relation APIs belong below public reflection.
Acquisition remains a checked capability boundary.

## 16. Certification requirements

This slice is complete only when tests establish at least:

1. `TypeDescriptor.of(value)` and runtime membership use the same recovered
   semantic type identity for every supported runtime value category;
2. generic runtime values preserve exact semantic arguments without
   class-name inference;
3. unsupported runtime forms fail closed instead of producing approximate
   descriptors;
4. recreating/evicting descriptor wrappers never changes subtype/membership
   results;
5. common immutable descriptor packs can be observed without requiring eager
   per-element heap allocation;
6. ordinary cached dispatch allocates no reflection descriptors/packs solely to
   select an arm;
7. a SurfaceDescriptor observed in one world stays frozen while a later query
   may observe a compatible newer world;
8. viewer-privileged surface cache population cannot reveal private entries to
   a weaker viewer;
9. MethodTable/DynamicRoute resolution selects the same logical arm as ordinary
   dispatch for equivalent inputs;
10. MethodDescriptor reconstruction/equality cannot forge DynamicMethod
    execution authority;
11. generated type reflection exposes only generated identity/safe surface and
    never target, handler or authority captures;
12. artifact round-trip reconstructs equivalent semantic descriptors without
    persisting runtime wrapper identity.
