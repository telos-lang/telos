# I4 — Executable Route Reflection

**Status:** Proposed implementation specification.
**Prerequisites:** I2 route kernel, I3 route descriptors/views, existing frozen `Method` semantics.
**Output:** route-aware `MethodTable` / `DynamicRoute` API whose resolution exactly matches dispatch.

## 1. Scope

Implement `DynamicRoute`, route-aware `MethodTable.lookup/resolve`, fixed-`G` and Dynamic-`G` arm resolution, phase-preserving failures, frozen route backing, and direct semantic-arm-to-method mapping.

## 2. Snapshot acquisition

A `MethodTable` observation binds behavior/effective behavior, viewer authority, and one published immutable `DispatchWorld`. `DynamicRoute` inherits that frozen snapshot. Pin/share only the route data required; do not deep-copy whole worlds by default.

## 3. Selector resolution

```text
lookup(selector)  = exact declaration only
resolve(selector) = exact first, then compatible rest declaration
```

No arm selection occurs in `MethodTable`.

## 4. `DynamicRoute` contents

A route snapshot stores/provides:

```text
requested exact selector
table-scoped effective RouteSetDescriptor
captured DynamicMethod implementations in descriptor arm order
ResolvedRouteArmKey -> captured method mapping
rest declaration provenance where applicable
frozen viewer/world backing
```

Synthetic route heads are not methods and are never present in the method view or mapping.

## 5. Fixed-G resolve

`DynamicRoute.resolve` performs:

1. validate generic argument arity/bounds and canonicalize supplied type arguments using ordinary route-instantiation rules;
2. on failure return `GenericInstantiationFailure`, before arm matching;
3. invoke I2 fixed-`G` selection with exact argument descriptors;
4. on no arm return `NoAdmittingArm`;
5. map the returned `ResolvedRouteArmKey.declaredArm` to the captured `DynamicMethod` without a signature rescan;
6. return `Selected(method)`.

The three outcomes are disjoint.

## 6. Dynamic resolve

`resolveDynamic` performs:

1. shared Dynamic-G inference;
2. on inference failure return `GenericInferenceFailure`;
3. otherwise invoke fixed-G route selection using the inferred `G`;
4. return selected method + inferred `TypeArgumentView`, or `NoAdmittingArm`.

Never try another `G` after a no-arm result.

## 7. Method mapping and arm identity

Use:

```text
DeclaredRouteArmId
ResolvedRouteArmKey = (DeclaredRouteArmId, exact selector)
```

The executable method corresponds to the declaration arm; the exact selector specialization is carried by the route snapshot/key. Build an indexed mapping when constructing the snapshot. No second signature/specificity loop is permitted.

## 8. Rest-backed snapshots

For rest-backed resolution:

```text
DynamicRoute.selector = requested exact selector
ResolvedRouteArmKey.selector = requested exact selector
DynamicMethod.declarationRoute = original rest declaration provenance
```

Do not manufacture pseudo-selectors.

## 9. Table-scoped descriptor agreement

`DynamicRoute.descriptor` contains exactly the semantic arm contracts represented by this snapshot after table scope, inheritance/shadowing, conditional admission rules applicable to the snapshot, and exact/rest selector resolution. `descriptor.arms.count == methods.count`; index-aligned elements correspond to the same declaration arm, even when implementations share a body.

## 10. Synthetic head invisibility tests

For a multi-arm selector, prove the compiler-owned route head:

- has no `Method`/`DynamicMethod` identity;
- does not increment `DynamicRoute.methods.count`;
- does not appear in method-family enumeration;
- has no implementation-kind or attribute reflection entry.

## 11. Frozen-world tests

Acquire route in W17, publish compatible W18, and prove the old route retains W17 captured methods while a new query observes W18. Ordinary nested sends from an old captured method remain live.

## 12. Dispatch agreement tests

For monomorphic, multi-arm, generic, rest, inherited, conditional, and no-arm fixtures compare the runtime planner's `ResolvedRouteArmKey` to `DynamicRoute`'s selected method/key.

## 13. Failure-phase tests

```text
MethodTable.resolve(absent selector) -> None
DynamicRoute.resolve(invalid supplied G) -> GenericInstantiationFailure
DynamicRoute.resolve(valid G, no arm) -> NoAdmittingArm
DynamicRoute.resolve(valid G, arm) -> Selected
DynamicRoute.resolveDynamic(inference failure) -> GenericInferenceFailure
```

No case may masquerade as another.

## 14. Allocation tests

Warm exact lookup, `methods.count/at`, fixed-G cache hit, and descriptor access must not require language collection allocation. First snapshot acquisition may allocate/pin a wrapper/backing object.

## 15. Migration

Migrate flat `MethodTable.lookup -> PositionalPack<DynamicMethod>` clients to `lookup/resolve -> DynamicRoute` plus `route.methods`. Any temporary helper projects from `DynamicRoute`; it does not preserve a second lookup algorithm.

## 16. Acceptance gate

I4 closes when route-aware reflection is principal, fixed-G generic-instantiation failure is explicit, synthetic heads are invisible, table-scoped descriptors align with method views, selection uses I2 without rescanning, frozen-world tests pass, and allocation probes meet requirements.
