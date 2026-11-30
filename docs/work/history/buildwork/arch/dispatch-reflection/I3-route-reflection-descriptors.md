# I3 — Route Reflection Descriptors and Immutable Views

**Status:** Proposed implementation specification.
**Prerequisites:** I1 semantic arm identity, I2 route kernel interfaces, and adoption of the packet's proposed named reflection-view model by its normative owners.
**Output:** canonical route/call-key descriptors plus authority-safe viewer-relative provenance.

## 1. Scope

Implement:

```text
RouteArmDescriptor(signature only)
RouteSetDescriptor
SurfaceEntry.route
SurfaceEntry.origins
CallKeyDescriptor
named immutable reflection views
viewer-safe origin projection
```

Do not add executable implementation identity to semantic descriptors.

## 2. Canonical arm descriptor

Build `RouteArmDescriptor` from canonical instantiated semantic arm signature only. It must not contain:

```text
Method/DynamicMethod handle
implementation kind/body pointer
DispatchWorld pointer
raw DeclaredRouteArmId/ResolvedRouteArmKey as public data
viewer-sensitive callable origin
```

Internal arm IDs may index the interner, but user-visible equality/canonicalization is semantic.

## 3. Route-set descriptor

Intern/canonicalize route sets by canonical ordered arm descriptors. `RouteSetDescriptor.arms` returns `RouteArmView`; wrapper identity is excluded from descriptor equality.

`RouteSetDescriptor.type` agrees with reified callable rules:

```text
1 arm  -> TypeDescriptor::Callable(signature)
2+ arms -> TypeDescriptor::Routes(CallableSignatureView)
```

## 4. Viewer-relative callable origin

Inventory all actual callable origins before freezing `CallableOriginDescriptor` cases:

```text
type/data/variant behavior
module functions
trait requirements/defaults
impl/conformance-provided members
generated forward/proxy stubs
native/intrinsic declarations
protocol-only structural contracts
other callable ownership forms discovered in source
```

Origin is **not** stored in `RouteArmDescriptor`. Build a viewer-scoped `RouteOriginView` aligned with `SurfaceEntry.route.arms`.

For each arm index:

```text
route.arms.at(i)       canonical contract
origins.at(i)          viewer-visible Option<CallableOriginDescriptor>
```

A weaker viewer may observe `None` where a stronger viewer sees provenance, while both still observe the same canonical route descriptor when the route itself is visible.

Tests must prove no private origin leak through descriptor identity, hashing, interning, cache keys, counts, or shared backing.

## 5. `SurfaceEntry` / `SurfaceDescriptor`

Migrate:

```text
SurfaceEntry.routes -> SurfaceEntry.route
SurfaceEntry.origins -> RouteOriginView
SurfaceDescriptor.entries -> SurfaceEntryView
SurfaceDescriptor.restEntries -> RestSurfaceEntryView
```

All views are immutable and authority-filtered. Rest declarations remain symbolic and represented once.

## 6. `CallKeyDescriptor`

Implement canonical reification for ground call keys from I1 descriptor-ready components. `typeArguments` returns `TypeArgumentView`.

Verify `TypeDescriptor.reflect<Site>()` and `reflect<Arm>()` without consulting proxy target state or executable method identity.

## 7. View backing

Implement compact internal view backing such as:

```text
(backing semantic/snapshot handle, start, length)
```

Requirements:

- O(1) count/index;
- deterministic order;
- no O(n) language collection allocation;
- safe descriptor/snapshot lifetime;
- no authority amplification;
- wrapper identity never participates in semantic equality.

The public named view types are `RouteArmView`, `TypeArgumentView`, `TypeDescriptorView`, `CallableSignatureView`, `SurfaceEntryView`, `RestSurfaceEntryView`, and `RouteOriginView` (plus `DynamicMethodView` implemented with I4 executable backing).

## 8. Authority projection

Do not hand a privileged raw slice to a weaker viewer when it contains hidden members/provenance. Use viewer-specific filtered slices, checked index projections, or compact frozen projections.

Prevent:

```text
hidden selector leak
hidden arm-count leak
private origin leak
private source owner leak
```

where existing reflection authority says those facts are inaccessible.

## 9. Tests

### Canonical descriptors

- one-arm and multi-arm route descriptors;
- canonical ordering;
- equal contracts produce equal descriptors across viewers;
- shared native body does not collapse distinct arm descriptors;
- protocols expose route contracts without methods;
- rest declarations remain finite.

### Origin authority

- privileged viewer sees allowed origin;
- weaker viewer sees `None`/filtered provenance;
- canonical `RouteArmDescriptor` and `RouteSetDescriptor` identity does not change solely because origin visibility differs;
- cache reuse cannot leak hidden provenance.

### Views

- count/index/order semantics for every named view;
- warm enumeration does not allocate a language collection;
- wrapper identity does not affect descriptor equality;
- views cannot outlive backing incorrectly.

## 10. Acceptance gate

I3 is complete when canonical route descriptors are authority-independent, origin metadata is viewer-projected separately, ground call keys reify canonically, all named reflection views exist with nonallocating-capable backing, and the authority/canonicalization/allocation tests pass.
