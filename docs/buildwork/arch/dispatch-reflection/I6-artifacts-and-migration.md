# I6 — Artifact Inventory, Schema Migration, Universe Migration, and Compatibility Cleanup

**Status:** Proposed implementation specification.
**Prerequisites:** I1–I5 semantic/API shapes sufficiently stable.
**Hard gate:** callable-origin public cases inventoried before encoding new portable provenance tags.

## 1. Inventory-first rule

Do **not** begin by inventing new artifact records. First inventory the current compiler/linker artifact representation for:

```text
route declarations/arms
selector/rest provenance
generic binders/instantiations
surface entries
callable origins/owners
method implementation linkage
type-descriptor/reification data
```

Produce a short schema map showing which new semantic facts are already derivable after load and which genuinely require portable bytes.

Only facts that cannot be reconstructed deterministically from existing portable semantic data may justify a schema addition.

## 2. Artifact principles

Artifacts persist portable semantic identity, not materialized reflection/runtime state. Forbidden bytes include live `DynamicRoute`/`MethodTable` objects, view wrapper/backing pointers, `DispatchWorld` pointers, GC handles, frame windows, `Proceed`/`Invocation` captures, native function pointers, and process-local IDs without a portable encoding contract.

## 3. Arm identity encoding

The current source has `MethodRoute::Arm` runtime metadata and `Bytecode::RouteArm` / `RouteArmSlot`, but these are not portable semantic route-arm records: artifact capture rejects a runtime typed route head. Universe images carry route instructions with no new bytes: the validator (`validate_typed_routes`) recertifies each `RouteArm`/`RouteArmSlot` against the route sets the loaded snapshot re-forms on import, keying an arm by its installing class block, side, selector and canonical rank, and the loader rebuilds the diagnostic product from the snapshot plus the `route-expected-*` metadata roots. Images without a snapshot still reject route instructions; package images are not yet recertified, so their arms load without a route-miss diagnostic product. Module-function routes and arms outside module initializers are not yet certified. Where a stable arm key is needed, persist/reconstruct `DeclaredRouteArmId` from canonical declaration structure. `ResolvedRouteArmKey` is normally reconstructed from `(DeclaredRouteArmId, requested exact selector)` and need not create an infinite table of rest specializations.

Keep semantic declaration identity separate from executable implementation linkage so multiple arms may share a body.

## 4. CallKey descriptor support

Before adding a dedicated CallKey artifact record, determine whether ground `CallKeyDescriptor` is fully reconstructible from existing portable type/surface data:

```text
receiver type
exact selector
fixed G
instantiated argument/call signature
result
```

If reconstructible, add no redundant record. If not, encode only the missing canonical semantic facts.

`RouteArm`/`Intercepted` remain derived evidence and are never serialized as wrapper descriptor forms.

## 5. Callable-origin encoding

After source inventory ratifies `CallableOriginDescriptor` cases:

- reuse existing owner/declaration references where portable;
- add tags only for origin categories not otherwise reconstructible;
- keep viewer authority out of artifact presence semantics;
- filter provenance at reflection observation time;
- never make private origin part of canonical `RouteArmDescriptor` identity.

## 6. Versioning decision

After the inventory, decide whether the final delta is:

- no schema change;
- backward-compatible optional additions;
- or a format-version bump.

A bump is required only when old readers cannot correctly interpret required new semantic structure. Never silently reinterpret old bytes.

## 7. Validation

Depending on the actual schema delta, validate at least:

- route-arm references/ordering;
- exact/rest selector provenance;
- generic binder/type-argument validity;
- semantic-arm-to-implementation signature agreement;
- portable origin references/tags;
- absence of runtime/view/world/frame identities.

## 8. Universe source migration

Apply final public names:

```text
RouteDescriptor        -> RouteArmDescriptor
SurfaceEntry.routes    -> SurfaceEntry.route
Interceptor<S>         -> Intercept<S>
Transformer<S,T>       -> Transform<S,T>
around(...)            -> intercept(...)
```

After the relevant amendments are adopted, add the named reflection view types, `RouteArm<S>`, `RouteSetDescriptor`, `CallKeyDescriptor`, `DynamicRoute`, and structured resolution results.

`Proceed` becomes a sealed intrinsic capability trait; no compatibility path may make it user-implementable.

## 9. Compatibility policy

Choose atomic migration or temporary aliases before corpus changes. Aliases may preserve spelling only; they cannot introduce a second descriptor/dispatch/interception authority.

## 10. Generated Universe artifact

After source migration and schema decision:

1. regenerate `artifacts/universe.telosc` using the canonical build procedure;
2. validate roundtrip and version behavior;
3. compare deterministic output where expected;
4. run Universe source diagnostics;
5. inspect decoded bytes for forbidden runtime identities.

## 11. Corpus migration inventory

Search at minimum for:

```text
RouteDescriptor
SurfaceEntry.routes
Interceptor
Transformer
around
primitive/class Proceed assumptions
MethodTable.lookup/resolve flat-arm assumptions
PositionalPack<DynamicMethod>
```

Classify every retained hit as intentional compatibility/history/test data.

## 12. Roundtrip/cross-version tests

Cover one-arm, multi-arm, generic, rest, origin categories, CallKey reification, shared implementation bodies, source-vs-artifact reflection equivalence, and source-vs-artifact dispatch selection equivalence.

If the format changes, old/new reader combinations must fail explicitly or reconstruct exactly according to the version policy.

## 13. Acceptance gate

I6 closes when the inventory proves every encoded addition necessary, the final artifact delta is minimal and portable, source/generated Universe use one API scheme, no live reflection/capability state is serialized, stale names are classified/removed, and roundtrip/version/determinism checks pass.
