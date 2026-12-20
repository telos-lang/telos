# Reflection authority

Status: **authoritative for Telos NEXT**, promoted 2026-11-29 from ratified buildwork; structural observation reconciled 2026-11-30.

Reflection observes semantic identities and live runtime state under ordinary Telos authority. It does not introduce a second capability system.

## 1. Identity is authority-independent

Authority may change what a caller may observe, but never the semantic identity of a type, selector, declaration, route, variant, product, family fragment, or descriptor.

- **AUTH-IDENTITY-INDEPENDENT.** The same semantic entity retains one identity across viewers.
- **AUTH-OBSERVATION-RELATIVE.** Viewer authority may filter metadata projected for that identity.
- **AUTH-CACHE-NOT-AUTHORITY.** Cached or interned privileged metadata is never reusable as permission.
- **AUTH-DESCRIPTOR-NOT-PERMISSION.** Possessing a canonical descriptor does not authorize inspection of otherwise inaccessible declaration details.

## 2. Viewer-relative reflection

The canonical public reflection surface uses explicit viewers where observation is visibility-sensitive:

```telos
descriptor.surface(viewedFrom: viewer)
descriptor.structural(viewedFrom: viewer)
descriptor.isSubtype(of: other, viewedFrom: viewer)
constructor.declarationMetadata(viewedFrom: viewer)
```

The viewer controls projection, not identity. Public/default projections may be used when stronger viewer authority is unavailable.

A `SurfaceDescriptor` is therefore a viewer-scoped observation of one semantic type surface, not the type's identity itself.

## 3. Structural reflection

Whether a type participates in compiler-derived `Product`, `OrderedProduct`, `UnorderedProduct`, or `Sum` capability is a semantic fact. Visibility does not create or destroy conformance.

Observation of non-public structural detail remains authority-sensitive. In particular:

- product component projections may be filtered;
- sum root structural requirements may be filtered;
- variant identities may be filtered where their declaration access requires it;
- exact-variant payload projections may be filtered;
- private declaration metadata may not be recovered from an interned descriptor;
- structural classification does not imply unrestricted shape inspection.

A viewer-scoped `StructuralObservation` is a projection, not proof that omitted
structure is semantically absent. Complete declaration metadata requires the
separately authorized metadata surface.

Recognized public products such as Tuple and Record expose the structure promised by their public type forms (proper Pack retired per TDR-0111). User data declarations remain subject to normal visibility.

## 4. Callable capability provenance

Executable capabilities retain the authority under which they were legitimately acquired.

This applies to:

- `Family<P>` and `UnboundFamily<S,P>`;
- `AssociatedFamily<P>`;
- `UnboundFrozenFamily<S,P>` and `FrozenFamily<P>`;
- `Method<H,Sel,F>`, `BoundMethod<H,Sel,F>`, and `DynamicMethod`;
- generated Proxy/attenuated capabilities.

Moving, storing, binding, wrapping, erasing, or narrowing a capability cannot increase its authority.

Possession of a legitimately delegated executable capability is sufficient to exercise the operation authority carried by that capability. It does not permit recovery of unrelated private members or stronger reflective authority.

`AnyFamily` and `AnyFrozenFamily` deliberately erase static type information only; erasure is not authority amplification.

## 5. Descriptors versus executable handles

Descriptive reflection and executable capability remain separate.

```text
MethodDescriptor / RouteDescriptor / SurfaceDescriptor
    observation only

DynamicMethod / Method / Family / FrozenFamily
    executable authority
```

Resolving a route or reading a MethodDescriptor never manufactures a DynamicMethod. Exact executable acquisition is explicit and authority-checked through the callable-reflection API.

## 6. ReflectionCapability

`ReflectionCapability` is a live class because it is an authority token, not immutable metadata.

Its existence does not make all reflection capability-gated. Ordinary viewer-relative public reflection remains available through the APIs that specify it. Operations that require privileged authority must require the appropriate capability explicitly.

## 7. Proxies and generated behavior

Generated proxy reflection exposes the generated type/surface promised by the proxy. Reflection does not unwrap hidden target state or captured implementation details.

A privileged cache cannot be used to bypass the weaker surface of a proxy or attenuated capability.

## 8. DispatchWorld interaction

Reflection observations that depend on effective behavior are world-relative. A descriptor or table may remain a frozen observation of the world in which it was produced; later publication may produce a different observation.

Current DispatchWorld compatibility rules remain authoritative. Authority-sensitive caches must therefore be keyed/guarded by both the semantic/world dependency and the applicable viewer authority.

## Invariants

| ID | Rule |
|---|---|
| AUTH-IDENTITY-INDEPENDENT | authority never changes semantic identity |
| AUTH-OBSERVATION-RELATIVE | metadata projection may vary by viewer |
| AUTH-CACHE-NOT-AUTHORITY | caches store data, not permission |
| AUTH-DESCRIPTOR-NOT-PERMISSION | descriptor possession does not reveal private structure |
| AUTH-STRUCTURAL-GLOBAL | structural capability conformance is not viewer-relative |
| AUTH-STRUCTURAL-PROJECTION | structural views are authority-filtered projections and do not prove hidden structure absent |
| AUTH-CAPABILITY-PROVENANCE | executable capabilities retain acquisition provenance |
| AUTH-CAPABILITY-NO-ESCALATE | transport/erasure/binding cannot amplify authority |
| AUTH-DESCRIPTOR-NONEXECUTABLE | descriptive reflection does not create executable handles |
| AUTH-PROXY-NO-UNWRAP | proxy reflection cannot reveal hidden target state |
