# Runtime typing reflection

Status: **authoritative for Telos NEXT**, accepted 2026-11-16; reified-type/reflection buildwork consolidated 2026-11-29; structural observation reconciled 2026-11-30.

Semantic ownership: source-owned runtime type descriptors, callable/route
descriptors, viewer-relative surface descriptors, descriptive method-table
reflection and the distinction from separately acquired executable Methods.

Related specifications:
[Type values](../typing/type-values.md),
[Dispatch](../dispatch/README.md),
[Module functions](../callables/functions.md), and
[Structural reflection](structural.md),
[Descriptor canonicalization](descriptor-canonicalization.md), and
[Reflection authority](authority.md).

## 1. Three distinct observations

Telos distinguishes:

```text
value.class            live runtime behavior used for dispatch
value : T              static semantic typing judgment
TypeDescriptor.of(v)   reified semantic type description
```

No one of these may be substituted for another merely because their display
names happen to agree.

## 2. Type descriptors

The public descriptor algebra is source-owned intrinsic data.

```telos
intrinsic data TypeDescriptor {
  Applied(_ head: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)
  Variant(_ sum: TypeDescriptor, _ selector: Selector)
  Existential(_ traitConstructor: TypeConstructor,
              _ arguments: PositionalPack<TypeDescriptor>)
  Tuple(_ elements: PositionalPack<TypeDescriptor>)
  Record(_ row: RecordRowDescriptor)
  Callable(_ signature: CallableSignature)
  Routes(_ arms: PositionalPack<CallableSignature>)
  Intersection(_ members: PositionalPack<TypeDescriptor>)
  Surface(_ surface: SurfaceDescriptor)
  Generated(_ identity: GeneratedTypeIdentity, _ surface: SurfaceDescriptor)
  Union(_ members: PositionalPack<TypeDescriptor>)
  Singleton(_ value: Any)
  Meta(_ instance: TypeDescriptor)
  Parameter(_ parameter: ParameterIdentity)
  Top
  Bottom
}
```

The canonical reflective operations are:

```telos
TypeDescriptor(of: value)
TypeDescriptor.reflect<T>()
descriptor.isSubtype(of: other, viewedFrom: viewer)
descriptor.surface(viewedFrom: viewer)
descriptor.structural(viewedFrom: viewer)
descriptor.isGenerated
```

`descriptor.structural(viewedFrom:)` returns the viewer-scoped
`StructuralObservation` defined by [Structural reflection](structural.md). It
observes structural projection without changing the descriptor's semantic identity
or authorizing stronger declaration metadata.

The infix `<:` descriptor member proposed in older buildwork is not part of
the current public API.

## 3. Declaration and callable metadata

`TypeConstructor` is the canonical reflected identity of a nominal
declaration and retains its owning `Module`, `DeclarationForm`, and declared
type parameters.

Generic and callable descriptors preserve semantic structure:

- `TypeParameterDescriptor` and `GenericParameterDescriptor`;
- `ParameterIdentity` by declaration or binder position;
- normalized `BoundDescriptor` values;
- `ParameterDescriptor` including positional, labeled, rest and assigned
  parameters;
- `CallableSignature` including generic binders, parameters, result and
  `isConst`.

Parameter spelling is not semantic parameter identity.

## 4. Ground runtime reification

`TypeDescriptor.of(value)` describes the exact semantic runtime type whenever that value category has a canonical source-owned descriptor representation. Generic specialization, exact variant state, callable contract, and other semantic type arguments must come from retained semantic metadata; they are never reconstructed from an erased runtime class.

Runtime representation is category-specific. Exact type recovery may use a runtime behavior/specialization descriptor, variant specialization, generic environment, immediate-tag metadata, or another canonical substrate. The language does not require one universal per-value `TypeId` machine word.

Reification fails closed for runtime forms that have no canonical
source-owned descriptor representation rather than fabricating an approximate
descriptor from a class name.

In particular, `Dynamic`, unresolved type-level lambdas, and arbitrary
runtime-special forms do not gain invented descriptor cases.

Generic arguments are preserved from semantic metadata. They are not inferred
from an erased runtime class.

Canonical semantic type nodes may be interned and addressed by compact process-local handles. Such a handle is meaningful only in its owning runtime/type arena and is never a portable semantic identity. Materialized `TypeDescriptor` wrappers may be cached, recreated, or weakly retained without changing type identity. Relation caches may be bounded/evictable; behavior-sensitive answers remain world-guarded and authority-sensitive projections remain viewer-guarded.

Canonical formation, alpha-normalized binders, durable structural fingerprints, singleton admission, and union/intersection representation are owned by [Descriptor canonicalization](descriptor-canonicalization.md).

## 5. Generated and synthetic behavior types

`TypeDescriptor::Generated(identity, surface)` represents a source-less
generated type, such as a generated proxy type, when its semantic identity is a
generated identity.

A canonical module-behavior holder is different: module functions already have
a stable synthetic declaration identity `<module-behavior>`. Reflection
materializes that holder as an ordinary zero-argument
`TypeDescriptor::Applied(TypeConstructor(...), Pack())` whose constructor is
owned by the canonical module. It does **not** use a separate
`TypeDescriptor::ModuleInstance` case.

**REFL-MODULE-SYNTHETIC-APPLIED.** Stable module behavior is reified through its
synthetic declaration identity and `Applied`, not a private descriptor case.

## 6. Route and surface descriptors

Selector and route identity are owned by the
[dispatch suite](../dispatch/README.md). Reflection uses the same objects:

- `DispatchRoute::Exact(selector)`;
- `DispatchRoute::RestMethod(base, shape)`;
- `RouteDescriptor(signature, origin)`;
- `BehaviorOrigin::{Type, Module}`;
- `RouteSetDescriptor`;
- `SurfaceEntry`, `RestSurfaceEntry`, `SurfaceResolution`;
- `SurfaceDescriptor(entries, restEntries, tail)`.

A surface descriptor is viewer-scoped. Its contents may be filtered by access
authority without changing the identity of the represented type or selector.

## 7. Descriptive route reflection and executable Method capabilities

Semantic route contracts and descriptor views are not executable handles.

`MethodDescriptor` describes one logical arm; `MethodTable` is an immutable
descriptive snapshot of a behavior's declared/effective logical arms. A
`DynamicRoute` is likewise an **observational** frozen route-set projection
for an exact selector. Its fixed/dynamic resolution operations select
`MethodSelectionDescriptor` or `MethodResolution` data using the ordinary
route kernel; they do not acquire executable handles. Both tables and route
views may internally reference immutable world-owned arm metadata without
granting the observer invocation authority.

`DynamicMethod` is a **separately acquired, frozen exact implementation**
capability. Its public `descriptor` projects the implementation kind,
declaration route, holder, signature, conditionality and attributes. Its
private implementation identity, acquisition authority and lifetime roots
cannot be reconstructed from that descriptor. Publication of a later
DispatchWorld never changes the captured implementation, although sends
initiated inside its body can themselves be live.

`UnboundFrozenFamily`/`FrozenFamily` carry executable frozen-inventory
authority; `Family` carries live operation authority. Neither category is
silently manufactured by descriptive `MethodTable`/`DynamicRoute`
resolution. Exact Method acquisition and checked invocation are owned by
[callable reflection](../dispatch/callable-reflection.md) and
[checked boundaries](../dispatch/checked-boundaries.md).

**REFL-ROUTE-SHARED-KERNEL.** Reflective route resolution must agree with normal
dispatch generic inference/admission/least-arm selection.

**REFL-OBSERVATION-NONEXECUTABLE.** MethodDescriptor, MethodTable and
DynamicRoute observation and resolution cannot confer executable authority.

**REFL-METHOD-EXACT-FROZEN.** A DynamicMethod is a separately acquired exact
implementation capability whose implementation identity is frozen, not a live
virtual route lookup.

## 8. Implementation classification

`ImplementationKind` distinguishes source, native, intrinsic, primitive,
forwarding, proxy, trait-provided, and module-projection implementations.
Module projections further distinguish binding getters/setters, static
constants, declaration/child-module getters, and route aliases.

These are reflection classifications; they do not create alternative dispatch
paths.

## 9. Authority

The full authority model is specified by [Reflection authority](authority.md).

A descriptor's semantic identity is authority-independent. Viewer-sensitive
operations such as `surface(viewedFrom:)` filter observation.

- cached privileged observations are not reusable as permission;
- possession of `TypeDescriptor` does not expose private representation;
- possessing a `MethodTable` or route descriptor does not by itself grant
  invocation authority that was not legitimately acquired;
- proxy/callable authority rules remain owned by the dispatch capability
  specifications.

## 10. Typing query shells

`TypingContext`, `Typing`, and `ReflectionCapability` exist as public
reflection support types, and tooling result sums exist for incomplete source
queries. Their historical proposed method surface (`Typing.current`,
profiles, refresh APIs, and similar operations) is **not** authoritative until
those operations are specified and implemented.

The current result sums are `TypingResult`, `TypeRelationResult`, and
`MemberLookupResult`; internal failures are not represented as successful
semantic facts.

## 11. Normative invariants

| ID | Rule |
|---|---|
| REFL-DESCRIPTOR-SOURCE | the public type descriptor algebra is defined by Universe source |
| REFL-NO-CLASS-INFERENCE | descriptor identity never reconstructs missing generic arguments from runtime classes |
| REFL-MODULE-SYNTHETIC-APPLIED | module behavior uses synthetic declaration identity plus `Applied` |
| REFL-VIEWER | surface and structural observation are viewer-relative |
| REFL-STRUCTURAL-PROJECTION | structural observation is a viewer-scoped projection, not authority to hidden shape |
| REFL-CACHE-NOT-AUTHORITY | cached metadata does not grant access |
| REFL-CONTRACT-HANDLE-SPLIT | route contracts and executable method handles are distinct |
| REFL-ROUTE-SHARED-KERNEL | reflective resolution agrees with ordinary route selection |
| REFL-OBSERVATION-NONEXECUTABLE | reflected routes and tables cannot confer execution authority |
| REFL-METHOD-EXACT-FROZEN | acquired DynamicMethod captures a frozen exact implementation |
| REFL-FAIL-CLOSED | unsupported runtime type forms are not approximated into false descriptors |
