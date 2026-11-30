# Proposed Cross-Amendment — Families and Reflection Authority

**Status:** Derived integration amendment. Apply only where adoption of route views/snapshots creates obligations not already entailed by existing `families.md` / `reflection-authority.md` rules.
**Targets:** `families.md`, `reflection-authority.md`.
**Purpose:** Align route-aware executable snapshots and zero-allocation logical views with existing family provenance, world snapshot, proxy attenuation, and viewer rules.

## 1. `families.md` additions

### Frozen executable backing

Add:

- **FAM-FROZEN-BACKING.** `MethodFamily`, `BoundMethodFamily`, and any route-aware executable snapshot derived from them retain immutable backing sufficient to preserve their acquired implementation set across later world publication.
- **FAM-VIEW-NO-DANGLING.** A family may expose immutable method/route views backed by a pinned world or compact frozen slice; publication cannot invalidate a previously returned view.
- **FAM-ROUTE-CONTRACT-SEPARATE.** A family's structural callable/route type is not its executable method identity. Structural route descriptors remain semantic reflection values.

### Route-aware relationship

Where a family contains a multi-arm selector route, executable arm selection uses the same route-resolution kernel as ordinary sends and `DynamicRoute`. No family-specific arm specificity algorithm is introduced.

## 2. `reflection-authority.md` additions

### Backing storage is not authority

Add:

- **AUTH-VIEW-NO-AMPLIFY.** Possession of a view/cached backing handle does not grant authority to observe entries hidden from the current viewer.
- **AUTH-CANONICAL-BACKING.** Canonical interned descriptor backing may be shared across viewers only when the exposed projection filters all authority-sensitive information before observation.
- **AUTH-EXEC-SNAPSHOT.** An executable snapshot preserves only the authority legitimately captured/acquired at creation; later wrapping, binding, indexing, or view conversion cannot strengthen it.

### Proxy / interception opacity

Preserve `REFL-NO-UNWRAP` and extend explicitly to proceed authority:

- **AUTH-PROCEED-OPAQUE.** Reflection/conformance checks may reveal that a runtime value satisfies `Proceed<S,Arm>`, but cannot reveal the continuation target, next proxy, hidden method, creator authority, frame pointer, world pointer, or captured argument storage through that fact.
- **AUTH-INVOCATION-OPAQUE.** `Invocation` public projections do not constitute authority to inspect target/interceptor internals.

### Route origins

Callable origin is viewer-scoped observation metadata and is not part of canonical `RouteArmDescriptor` identity. A `CallableOriginDescriptor` returned through `SurfaceEntry.origins` must not reveal inaccessible/private declaration provenance merely because lower-level route backing contains it.

Add:

- **AUTH-ORIGIN-FILTER.** Origin metadata is projected under the same viewer/access authority as the route/member whose origin is exposed.
- **AUTH-ORIGIN-NONCANONICAL.** Viewer-sensitive origin metadata is not stored in canonical `RouteArmDescriptor` identity; `SurfaceEntry.origins` is a separate viewer-scoped projection.

## 3. Delegation diagnostics

Existing family/proxy capability delegation diagnostics remain lint/audit policy, not the safety boundary. Immutable captured provenance and controlled acquisition remain the safety mechanism.

A future general non-delegation policy must apply consistently to families, proceed capabilities, closures, and equivalent callable capabilities; this amendment does not invent a Proceed-only delegation rule.

## 4. Invariants

| ID | Statement |
|---|---|
| FAM-FROZEN-BACKING | executable families retain immutable acquired implementation backing. |
| FAM-VIEW-NO-DANGLING | family/route views survive later publication safely. |
| FAM-ROUTE-CONTRACT-SEPARATE | structural route type and executable implementation remain distinct. |
| AUTH-VIEW-NO-AMPLIFY | reflection views cannot strengthen authority. |
| AUTH-CANONICAL-BACKING | shared canonical backing is filtered at the observation boundary. |
| AUTH-EXEC-SNAPSHOT | executable snapshots preserve, never amplify, captured authority. |
| AUTH-PROCEED-OPAQUE | proceed reflection exposes no continuation internals. |
| AUTH-INVOCATION-OPAQUE | invocation reflection exposes only declared typed projections. |
| AUTH-ORIGIN-FILTER | callable origin metadata obeys member/route access authority. |
| AUTH-ORIGIN-NONCANONICAL | viewer-sensitive origin data is separate from canonical route identity. |
