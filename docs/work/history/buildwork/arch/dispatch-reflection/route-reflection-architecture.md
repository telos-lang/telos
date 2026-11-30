# Route Reflection Architecture

**Status:** Proposed architecture specification.
**Builds on:** `route-sets.md`, `reflection.md`, `reified-types.md`, `methods.md`, `families.md`, `surfaces.md`, `reflection-authority.md`.
**Purpose:** Establish a three-layer model for route reflection so structural callable types, semantic route contracts, viewer-relative provenance, and executable implementations remain distinct.

## 1. Three reflection layers

```text
Layer A — structural/type reflection
    CallableSignature
    TypeDescriptor::Callable
    TypeDescriptor::Routes
    CallKeyDescriptor

Layer B — semantic route-contract reflection
    RouteArmDescriptor
    RouteSetDescriptor
    SurfaceEntry
    viewer-relative callable-origin projection

Layer C — executable reflection
    Method
    DynamicMethod
    DynamicRoute
    MethodFamily
    BoundMethodFamily
    MethodTable
```

Traits/evidence express static relationships; descriptors express semantic contracts; executable handles express captured implementations.

## 2. Layer A — structural types

A structural callable descriptor contains no executable holder/body/world identity. `TypeDescriptor::Routes` is the canonical reification of a multi-arm callable type; one arm remains `TypeDescriptor::Callable`.

A ground `CallKey<S,Sel,G,A>` reifies as `CallKeyDescriptor`. The generic environment is already fixed, so the embedded callable signature is monomorphic with respect to `G`.

## 3. Layer B — canonical route contracts

The canonical one-arm descriptor is:

```telos
intrinsic data RouteArmDescriptor(
  signature: CallableSignature,
)
```

It deliberately contains **no viewer-sensitive origin field**. Canonical route identity must be the same for every viewer entitled to observe the route contract.

A route set is:

```telos
intrinsic data RouteSetDescriptor internal(
  arms: RouteArmView,
)
```

`RouteSetDescriptor` equality/hashing is defined by the canonical ordered arm sequence; `RouteArmView` wrapper identity is irrelevant.

### 3.1 Viewer-relative provenance

Callable origin is observation metadata, not route-contract identity. `SurfaceEntry` carries a parallel viewer-scoped origin projection:

```telos
intrinsic data SurfaceEntry(
  selector: Selector,
  presence: Presence,
  route: RouteSetDescriptor,
  origins: RouteOriginView,
  routable: Bool,
  isFinal: Bool,
)
```

`origins.count == route.count`, and `origins.at(i)` describes only the origin metadata visible to the viewer for `route.arms.at(i)`. A hidden origin is `None`; this does not change the canonical arm descriptor.

This removes the authority/canonicalization conflict: privileged backing may contain provenance, but canonical `RouteArmDescriptor` identity never embeds authority-sensitive data.

### 3.2 Origin abstraction

`CallableOriginDescriptor` must cover the public origin categories eventually ratified by `reflection.md` (type/module/trait/conformance/generated/etc.). The exact sum remains an artifact/API inventory decision, but all cases are viewer-filtered observation values rather than canonical route identity.

## 4. Layer C — executable reflection

`Method` / `DynamicMethod` remain one exact executable arm implementation. Multiple semantic arm contracts may share one body; a protocol route may have no executable method at all.

The synthetic multi-arm route head is never a `Method`/`DynamicMethod` and is absent from executable reflection collections.

## 5. `DynamicRoute`

This packet proposes `DynamicRoute` as a native primitive reflection class with frozen snapshot semantics:

```telos
native primitive class DynamicRoute is Object {
  native selector -> Selector
  native descriptor -> RouteSetDescriptor
  native methods -> DynamicMethodView

  native resolve(
    typeArguments: TypeArgumentView,
    for arguments: TypeDescriptorView,
  ) -> RouteMethodSelection

  native resolveDynamic(
    for arguments: TypeDescriptorView,
  ) -> DynamicRouteResolution
}
```

Object/wrapper identity is not route-contract identity. Two `DynamicRoute` values may expose equal descriptors while capturing different worlds.

`descriptor` is the **effective semantic route represented by this frozen table snapshot and exact selector**, after exact/rest selector resolution and table scoping. It contains exactly the semantic arm contracts represented by `methods`, in the same canonical arm order, even if several arms share one implementation body.

`methods` contains exact executable arm implementations only. Compiler-owned synthetic route heads are invisible.

## 6. Selector resolution versus arm resolution

```telos
impl MethodTable {
  native lookup(_ selector: Selector) -> Option<DynamicRoute> // exact only
  native resolve(_ selector: Selector) -> Option<DynamicRoute> // exact, then rest
}
```

A `MethodTable` resolves declaration/selector presence. `DynamicRoute` resolves generic instantiation and the selected arm.

```text
selector/declaration resolution
        ↓
effective route snapshot
        ↓
fix or infer G
        ↓
shared arm selection
```

## 7. Phase-preserving results

Fixed-`G` resolution must represent invalid supplied generic arguments separately from route mismatch:

```telos
intrinsic data RouteMethodSelection {
  Selected(_ method: DynamicMethod)
  GenericInstantiationFailure(_ failure: GenericInstantiationDescriptor)
  NoAdmittingArm(_ failure: RouteMismatchDescriptor)
}

intrinsic data DynamicRouteResolution {
  Selected(_ method: DynamicMethod, _ typeArguments: TypeArgumentView)
  GenericInferenceFailure(_ failure: GenericInferenceDescriptor)
  NoAdmittingArm(_ failure: RouteMismatchDescriptor)
}
```

The diagnostic descriptor names may reuse existing compiler diagnostic data if equivalent. The **phase distinction is normative**.

Selector absence remains `MethodTable.lookup/resolve -> None`.

## 8. One shared route-selection authority

No reflection API implements its own signature scan/specificity algorithm. Fixed-`G` dispatch, `DynamicRoute.resolve`, Dynamic dispatch after inference, proxy arm selection, and family selection project the same semantic kernel.

Internally distinguish:

```text
DeclaredRouteArmId
    stable identity of one admitted declared arm

ResolvedRouteArmKey
    (DeclaredRouteArmId, exact selector specialization)
```

For an exact declaration the specialization is its selector. For a rest declaration the resolved key carries the requested exact selector without creating an infinite declaration table. Fixed `G` is carried separately by the route instantiation/selection result, not baked into `DeclaredRouteArmId`.

## 9. Static and executable reflection remain distinct

`SurfaceEntry.route` answers what semantic route contract a viewer can observe. `DynamicRoute` answers which executable arms a frozen behavior snapshot captured. Neither substitutes for the other.

## 10. Rest declarations

Rest-capable declarations remain symbolic and represented once. A rest-backed `DynamicRoute.selector` is always the requested exact selector; declaration rest provenance remains on method/declaration metadata.

## 11. Authority and snapshots

Canonical route descriptors contain only authority-independent semantic contract data. Viewer-sensitive origin metadata is projected separately. Executable `DynamicRoute`/`DynamicMethodView` values preserve only the authority legitimately acquired at creation and remain frozen across later world publication.

## 12. Invariants

| ID | Requirement |
|---|---|
| REFL-ROUTE-ARM | `RouteArmDescriptor` denotes one canonical semantic arm contract. |
| REFL-ROUTE-SET | `RouteSetDescriptor` denotes one canonical admitted route set. |
| REFL-ROUTE-NO-IMPL | route descriptors do not identify or invoke executable bodies. |
| REFL-ORIGIN-SEPARATE | viewer-relative callable provenance is separate from canonical route identity. |
| REFL-ORIGIN-ALIGNED | `SurfaceEntry.origins` is index-aligned with `SurfaceEntry.route.arms`. |
| REFL-DYNAMIC-ROUTE | `DynamicRoute` is a frozen executable route snapshot, not structural type reflection. |
| REFL-DYNAMIC-ROUTE-TABLE-SCOPE | its descriptor/method set is exactly the effective route represented by its frozen MethodTable scope. |
| REFL-ROUTE-HEAD-HIDDEN | synthetic route heads have no Method/DynamicMethod identity and never appear in `DynamicRoute.methods`. |
| REFL-RESOLUTION-PHASES | selector absence, generic instantiation/inference failure, no-arm, and selected-arm outcomes remain distinct. |
| REFL-RESOLUTION-KERNEL | reflection reuses dispatch's route-selection authority. |
| REFL-DECLARED-ARM-ID | stable declaration identity is distinct from exact rest-specialized route application identity. |
