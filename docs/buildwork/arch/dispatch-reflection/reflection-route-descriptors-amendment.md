# Proposed Amendment to `reflection.md` — Route Contract Descriptors

**Status:** Proposed normative amendment.
**Target:** `reflection.md`.
**Builds on:** `route-sets.md`, `reified-types.md`, `surfaces.md`, `reflection-authority.md`, `reflection-views-and-snapshots.md`.

## 1. Rename one-arm route descriptors

Replace `RouteDescriptor` with `RouteArmDescriptor`: the value describes one admitted arm, while a selector entry owns a route set.

## 2. Canonical contract identity excludes callable origin

The canonical descriptor is:

```telos
intrinsic data RouteArmDescriptor(
  signature: CallableSignature,
)
```

Callable origin is deliberately **not** a field of this canonical descriptor. Origin visibility is viewer-relative, while semantic arm contract identity must not change with viewer authority.

Add:

- **REFL-ROUTE-CANONICAL.** `RouteArmDescriptor` equality/canonicalization depends only on canonical semantic arm contract data.
- **REFL-ORIGIN-SEPARATE.** Callable origin/provenance is viewer-scoped observation metadata and does not participate in route-arm descriptor identity.

## 3. Callable origin observation

Retain/generalize `CallableOriginDescriptor` for public provenance values. Its exact sum cases are ratified after ownership inventory; conceptually it can cover type/module/trait/conformance/generated origins.

Origin values are exposed through `RouteOriginView` attached to a viewer-scoped `SurfaceEntry`, not embedded in canonical route descriptors.

A hidden/inaccessible origin appears as `None` and must not change `SurfaceEntry.route` descriptor identity.

## 4. Route-set descriptor

```telos
intrinsic data RouteSetDescriptor internal(
  arms: RouteArmView,
)

impl RouteSetDescriptor {
  const count -> Int
  const type -> TypeDescriptor
  const isMultiArm -> Bool { count > 1 }
}
```

The view type is the named immutable native primitive `RouteArmView` defined by the reflection-view architecture. Descriptor equality/hash is elementwise over the canonical arm sequence; wrapper identity is irrelevant.

## 5. Amend `SurfaceEntry` and `SurfaceDescriptor`

```telos
intrinsic data SurfaceEntry(
  selector: Selector,
  presence: Presence,
  route: RouteSetDescriptor,
  /// Viewer-scoped provenance, index-aligned with route.arms.
  origins: RouteOriginView,
  routable: Bool,
  isFinal: Bool,
)

intrinsic data SurfaceDescriptor(
  entries: SurfaceEntryView,
  restEntries: RestSurfaceEntryView,
  tail: RowTail,
)
```

Add:

- **REFL-SURFACE-ROUTE.** One exact selector entry exposes one semantic route set.
- **REFL-ROUTE-ADMITTED.** Every arm is admitted and in canonical route order.
- **REFL-ORIGIN-ALIGNED.** `origins.count == route.count`; index `i` describes viewer-visible provenance for `route.arms.at(i)`.
- **REFL-ORIGIN-FILTER.** Authority filtering occurs at surface observation; a privileged backing cache never makes private provenance visible to a weaker viewer.

## 6. Rest surface entries

`RestSurfaceEntry.declaration` uses `RouteArmDescriptor` for its one declared rest-capable contract, with viewer-scoped declaration origin stored/projected separately under the same authority rule.

Rest declarations remain one symbolic declaration. A `SurfaceResolution` specialized to an exact selector returns the exact-selector route contract while retaining declaration-route/rest provenance separately.

## 7. Semantic descriptor versus executable implementation

- **REFL-ROUTE-NO-IMPL.** Route descriptors carry no exact invocation authority.
- **REFL-ROUTE-NO-WORLD.** They expose no mutable/current `DispatchWorld` or executable cache identity.
- **REFL-ROUTE-SHARED-BODY.** Distinct arm contracts remain distinct even when they share one native/generated body.
- **REFL-ROUTE-HEAD-HIDDEN.** Synthetic route heads have no `Method`/`DynamicMethod` reflection identity.

Executable reflection remains owned by `methods.md`.

## 8. Named immutable reflection views

Use the proposed view types from `reflection-views-and-snapshots.md` after their normative adoption:

```text
RouteArmView
SurfaceEntryView
RestSurfaceEntryView
RouteOriginView
```

They provide immutable count/index semantics and may be backed by allocation-free canonical slices. Ordinary concrete collection materialization remains explicit.

## 9. Viewer/cache rules

Preserve `REFL-VIEWER`, `REFL-WORLD-CACHE`, and `REFL-AUTHORITY`, and add:

- **REFL-CACHE-NO-AUTHORITY.** Cache/backing possession is not permission.
- **REFL-CANONICAL-NO-PRIVATE-ORIGIN.** Canonical route descriptors never encode viewer-sensitive private origin data.

## 10. Invariants

| ID | Statement |
|---|---|
| REFL-ROUTE-ARM | `RouteArmDescriptor` denotes one canonical semantic arm. |
| REFL-ROUTE-SET | `RouteSetDescriptor` denotes one admitted semantic route set. |
| REFL-ROUTE-CANONICAL | canonical route-arm identity is authority-independent. |
| REFL-ORIGIN-SEPARATE | callable origin is viewer-scoped observation metadata. |
| REFL-ORIGIN-ALIGNED | surface origin projection is index-aligned with canonical arms. |
| REFL-ORIGIN-FILTER | inaccessible provenance is filtered without changing contract identity. |
| REFL-SURFACE-ROUTE | one exact surface entry contains one route-set descriptor. |
| REFL-ROUTE-ADMITTED | route-set arms are admitted and canonical. |
| REFL-ROUTE-NO-IMPL | route descriptors carry no exact invocation authority. |
| REFL-ROUTE-NO-WORLD | semantic route descriptors expose no live world/cache pointer. |
| REFL-ROUTE-SHARED-BODY | shared bodies do not collapse arm contracts. |
| REFL-ROUTE-HEAD-HIDDEN | synthetic route heads are absent from method reflection. |
| REFL-IMMUTABLE-VIEWS | descriptor collections use immutable named reflection views. |
| REFL-CACHE-NO-AUTHORITY | cached privileged metadata is not permission. |
