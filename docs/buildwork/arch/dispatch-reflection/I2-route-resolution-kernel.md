# I2 — Shared Route-Resolution Kernel

**Status:** Proposed implementation specification.
**Prerequisites:** I1 semantic arm identity/evidence; existing route-set dispatch semantics.
**Priority:** Critical architectural stage. No later reflection/interception selection path should land without this kernel.

## 1. Objective

Create one internal semantic/runtime authority for:

```text
fixed-G arm selection
Dynamic-G inference followed by fixed-G arm selection
```

and migrate every relevant consumer to it before deleting older ad hoc selection code.

## 2. Required conceptual APIs

Names are implementation-local; semantics are fixed.

### Fixed G

```text
select_route_arm(
    route_instantiation,
    fixed_generics,
    exact_argument_type_ids,
    captured_world_context,
) -> RouteSelection
```

where:

```text
RouteSelection =
    Selected(ResolvedRouteArmKey, implementation binding/provenance)
  | NoAdmittingArm(RouteMismatch)
```

### Dynamic G

```text
resolve_dynamic_route(
    effective_route,
    exact_argument_type_ids,
    captured_world_context,
) -> DynamicRouteSelection
```

where:

```text
DynamicRouteSelection =
    Selected(fixed G, ResolvedRouteArmKey, implementation binding/provenance)
  | GenericInferenceFailure(GenericInferenceDescriptor)
  | NoAdmittingArm(fixed G, RouteMismatch)
```

Selector absence does not belong in these APIs; it is an earlier selector/declaration-resolution phase.


## 2.1 Arm identity model

The kernel distinguishes stable declaration identity from selector-specialized application identity:

```text
DeclaredRouteArmId
ResolvedRouteArmKey = (DeclaredRouteArmId, exact selector specialization)
```

Fixed `G` is carried separately. This lets rest declarations remain finite while every resolved exact selector has an exact semantic arm key.

## 3. Kernel ownership

The kernel owns semantic arm choice only. It must not own:

- receiver/selector expression evaluation;
- exact-versus-rest declaration lookup;
- access checking that semantically precedes route instantiation;
- handler invocation;
- reflection wrapper allocation;
- final error rendering;
- exact `Method` invocation.

It may consume already-computed eligibility/conditional route information from the captured world.

## 4. Selection laws

The kernel must use the already-ratified route rules for:

- arm admission;
- generic instantiation;
- arm disjointness/overlap legality;
- least/more-specific arm selection;
- monotonicity;
- canonical tie-breaking only where semantically allowed;
- entry-check behavior;
- result covariance expectations.

Do not restate these as new algorithms in this implementation spec; call the existing semantic utilities or centralize them here.

## 5. Structured mismatch evidence

Return structured mismatch information sufficient for all consumers to project diagnostics.

At minimum support:

```text
which argument slots discriminated/rejected
expected admitted domain/union information
actual exact TypeIds/descriptors
selected/fixed G when available
route/declaration provenance necessary for diagnostics
```

Avoid rendered strings in the kernel.

## 6. Consumer migration order

Migrate in this order:

1. current ordinary typed-route send path, whose runtime arm choice is `VM::select_route_arm`;
2. any distinct Dynamic-generic route-inference path that source inventory finds; the current source has runtime value-based arm selection, but no separate Dynamic-`G` route-inference API;
3. bilateral operator route arm selection where it uses the same typed route machinery;
4. proxy stub selected exposed-arm path;
5. later I4 `DynamicRoute.resolve`;
6. later I5 proceed target sends through the ordinary send entry, not a special kernel shortcut.

Keep the current VM selector callable long enough for differential tests, then reduce it to an adapter over the shared authority. Do not count the checker's `RouteApplication::{Static, Residual}` as a second runtime selector: it computes the caller's static coverage/result contract from type facts.

## 7. Exact/rest boundary

The kernel receives an already-resolved exact-selector route instantiation.

Exact-versus-rest declaration selection remains outside:

```text
resolve exact selector across hierarchy
    ↓ miss
resolve compatible rest declaration
    ↓
specialize to exact selector shape
    ↓
route kernel
```

This prevents the arm selector from becoming a second selector-pattern engine.

## 8. World coherence

Every kernel invocation is associated with one captured immutable `DispatchWorld` or a semantic static snapshot equivalent.

Rules:

- no helper fetches “latest world” mid-selection;
- conditional applicability, implementation binding, arm availability, and final route contents come from that same world;
- cached verdicts are world-owned/keyed/guarded according to existing world rules.

## 9. Cache architecture

Preserve route optimization requirements:

- selected-arm cache hit allocates nothing;
- guard every runtime argument type distinction that affects the verdict;
- Dynamic inference caches also guard facts that fixed `G`;
- nondiscriminating slots are not tested;
- route decision structures are shared/reused when safe;
- semantic selection result is independent of cache representation.

## 10. Differential testing

During migration, add a test/debug mode that can execute both old and new selectors on the same semantic inputs without double-invoking user code.

Compare planning outputs only:

```text
selected arm identity
fixed G
no-arm outcome
structured mismatch class
```

Do not invoke both selected methods.

Cover:

- one arm;
- two disjoint arms;
- subtype-specific arms;
- generic arms;
- union-covered caller pack;
- rest-backed exact selector;
- conditional arm availability;
- inherited and trait-provided arms;
- Dynamic inference;
- no-admitting-arm;
- world publication boundary.

## 11. Reflection-ready API boundary

Expose an internal pure/planner-facing entry point suitable for I4 reflection that accepts descriptors/TypeIds and returns semantic selection data without constructing a `Message`, performing dNU, or invoking a method.

This is how reflection shares dispatch semantics without pretending to be a send.

## 12. Diagnostics tests

Verify existing runtime/static diagnostic classifications remain:

```text
selector absent              != no arm
GenericInferenceFailure      != no arm
invalid explicit G (at caller wrapper) != no arm
NoAdmittingArm               -> TypeError/argument-site failure where currently specified
selected result mismatch     -> result-site failure
```

## 13. Performance gate

Run existing VM/Wren route benchmarks after ordinary runtime paths migrate.

Specifically track:

- `Int + Int`;
- `Int + Float`;
- monomorphic ordinary send;
- multi-arm send;
- megamorphic receiver send;
- Dynamic multi-arm send.

Record instruction/lookup/cache-hit deltas where infrastructure permits.

## 14. Acceptance gate

I2 is complete when:

- all live runtime arm selection paths targeted by the stage use the shared authority;
- old arm-choice algorithms are removed or reduced to adapters calling the kernel;
- Dynamic inference is fixed once then feeds fixed-G selection;
- exact/rest resolution remains outside and correctly ordered;
- differential tests show no semantic disagreement;
- existing diagnostics preserve failure phase;
- benchmark regressions are within the accepted budget or explicitly dispositioned.
