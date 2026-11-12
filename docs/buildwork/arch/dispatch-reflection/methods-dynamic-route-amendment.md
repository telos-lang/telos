# Proposed Amendment to `methods.md` — Executable `DynamicRoute` Reflection

**Status:** Proposed normative amendment.
**Target:** `methods.md`.
**Builds on:** frozen method identity, route-set reflection, shared route-resolution authority, named reflection views.

## 1. Preserve exact method semantics

`Method` and `DynamicMethod` continue to denote one exact executable arm implementation captured from an executable world/snapshot.

- **MTH-IMPL-NOT-CONTRACT.** A method handle is executable identity, not merely a route descriptor.
- **MTH-CONTRACT-PROJECTION.** A method may project its semantic arm descriptor, but descriptor equality never substitutes for method identity.

## 2. `DynamicRoute`

Ratify the public reflection handle as:

```telos
native primitive class DynamicRoute is Object {
  /// Exact selector represented by this frozen executable route.
  native selector -> Selector

  /// Effective semantic route represented by this MethodTable snapshot and selector.
  native descriptor -> RouteSetDescriptor

  /// Exact executable arm implementations in descriptor arm order.
  /// Synthetic route heads never appear here.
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

`DynamicRoute` object/wrapper identity is not semantic route-contract identity. Two instances may expose equal descriptors while capturing different executable worlds.

`descriptor` is table-scoped: it contains exactly the effective semantic arms represented by this frozen route snapshot, after exact/rest selector resolution and table filtering/shadowing. Its arm order aligns with `methods`.

## 3. Structured selection results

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

If existing diagnostic descriptor types already encode the required data, those types may be reused. The result **cases and phase separation** are normative.

Fixed-`G` `GenericInstantiationFailure` covers invalid supplied generic arity, bounds, or substitution/instantiation state before argument-arm selection. It must never collapse into `NoAdmittingArm`.

## 4. Revise `MethodTable`

```telos
impl MethodTable {
  native lookup(_ selector: Selector) -> Option<DynamicRoute> // exact only
  native resolve(_ selector: Selector) -> Option<DynamicRoute> // exact, then rest
}
```

Arm selection belongs to `DynamicRoute`. Any flat arm-returning compatibility API is a derived projection and has no independent selection semantics.

## 5. Rest resolution

- **MTH-ROUTE-REST-ONCE.** Rest declarations remain one symbolic declaration.
- **MTH-ROUTE-EXACT-SELECTOR.** A rest-backed resolved route has the requested exact selector.
- **MTH-ROUTE-EXACT-FIRST.** Exact declaration lookup completes before compatible rest search.

Internally, a selected arm uses `ResolvedRouteArmKey = (DeclaredRouteArmId, exact selector specialization)`. Fixed `G` is carried separately.

## 6. Shared route kernel

- **MTH-ROUTE-KERNEL.** `DynamicRoute.resolve` validates supplied `G`, then invokes the same fixed-`G` route selector as dispatch.
- **MTH-DYNAMIC-G-KERNEL.** `resolveDynamic` uses shared Dynamic generic inference, then fixed-`G` selection.
- **MTH-NO-REFLECTION-ROUTER.** Reflection has no independent signature/specificity loop.

The selected semantic key maps directly to the captured `DynamicMethod`; there is no second signature search.

## 7. Synthetic route head invisibility

- **MTH-ROUTE-HEAD-HIDDEN.** Compiler-owned multi-arm dispatch heads have no `Method`/`DynamicMethod` identity and never appear in `DynamicRoute.methods`, `MethodTable` counts, method-family arm enumeration, or implementation-kind reflection.

## 8. Frozen snapshot semantics

- **WORLD-DYNAMIC-ROUTE-FROZEN.** A `DynamicRoute` retains its captured method set and implementation identities across later publication.
- **WORLD-DYNAMIC-ROUTE-BACKING.** Its views use pinned immutable world data or equivalent compact frozen backing.
- **WORLD-DYNAMIC-ROUTE-LIVE-NESTED.** Ordinary sends made inside a captured body remain live sends.

## 9. Static contract versus executable snapshot

```text
RouteSetDescriptor
    canonical semantic contract

DynamicRoute
    table-scoped frozen executable snapshot
```

A protocol may expose the former with no latter.

## 10. Authority

A captured `DynamicRoute` preserves only the method visibility/authority legitimately acquired by its originating `MethodTable` observation. It cannot unwrap proxy targets or reveal inaccessible implementations.

## 11. Invariants

| ID | Statement |
|---|---|
| MTH-IMPL-NOT-CONTRACT | method handles are executable identities, not route descriptors. |
| MTH-CONTRACT-PROJECTION | descriptors may be projected without identity collapse. |
| MTH-DYNAMIC-ROUTE | `DynamicRoute` is one frozen executable selector route. |
| MTH-DYNAMIC-ROUTE-TABLE-SCOPE | descriptor/methods exactly represent the frozen MethodTable route scope. |
| MTH-ROUTE-HEAD-HIDDEN | synthetic route heads are never reflected as methods. |
| MTH-ROUTE-REST-ONCE | rest declarations are represented once. |
| MTH-ROUTE-EXACT-SELECTOR | rest-backed resolution retains the requested exact selector. |
| MTH-ROUTE-EXACT-FIRST | selector resolution follows exact-before-rest order. |
| MTH-ROUTE-KERNEL | fixed-G reflective selection uses the dispatch route kernel. |
| MTH-DYNAMIC-G-KERNEL | Dynamic reflection shares Dynamic generic inference. |
| MTH-NO-REFLECTION-ROUTER | no reflection-only arm router exists. |
| MTH-FIXED-G-FAILURE | invalid supplied G is distinct from no-admitting-arm. |
| MTH-RESOLUTION-PHASES | selector absence, generic failure, no-arm, and selected are distinct. |
| WORLD-DYNAMIC-ROUTE-FROZEN | acquired routes remain frozen across publication. |
| WORLD-DYNAMIC-ROUTE-BACKING | executable route views cannot dangle after publication. |
