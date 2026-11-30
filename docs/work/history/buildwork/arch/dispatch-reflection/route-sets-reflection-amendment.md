# Proposed Amendment to `route-sets.md` — Route Reflection and Selection Kernel

**Status:** Proposed normative amendment.
**Target:** `route-sets.md`.
**Builds on:** route-set admission/specificity/world rules already ratified in Telos NEXT.

## 1. Route-arm semantic identity

Add:

- **ROUTE-DECLARED-ARM-ID.** Every admitted declared route arm has a stable internal `DeclaredRouteArmId` within the linked semantic/artifact model.
- **ROUTE-RESOLVED-ARM-KEY.** Exact/rest selector specialization yields `ResolvedRouteArmKey = (DeclaredRouteArmId, exact selector)`; fixed `G` is carried separately. Runtime executable worlds map the declaration identity to an effective implementation where appropriate.
- **ROUTE-ARM-CONTRACT.** A route arm's semantic identity includes its admitted callable contract after canonical generic binding/declaration normalization; it is not the address of a runtime method object or native body.
- **ROUTE-ARM-SHARED-BODY.** Distinct semantic arms may share one executable/native body without becoming the same arm contract.

## 2. Route-set descriptor relationship

Add:

- **ROUTE-DESC-SET.** A visible exact selector route is reflected as one `RouteSetDescriptor`, whose arms are canonical `RouteArmDescriptor` values in `ROUTE-CANONICAL` order.
- **ROUTE-DESC-ARM.** A `RouteArmDescriptor` describes one admitted semantic arm contract and carries no executable invocation authority.
- **ROUTE-DESC-TYPE.** The descriptor's structural callable type is `Callable` for one arm and canonical `Routes` for two or more arms.

The actual descriptor declarations are owned by `reflection.md` / `reified-types.md`.

## 3. Shared selection service

Make explicit the semantic operation already required by route dispatch:

```text
RouteInstantiation
+ fixed G
+ exact argument TypeDescriptors
→ Selected(ResolvedRouteArmKey) | NoAdmittingArm(RouteMismatch)
```

Add:

- **ROUTE-SELECTION-AUTHORITY.** Runtime send dispatch, proxy route entries, and executable reflection use this same semantic selection authority.
- **ROUTE-SELECTION-WORLD.** Selection uses only the effective route from the operation's captured `DispatchWorld`.
- **ROUTE-SELECTION-FIXED-G.** Once `G` is established, arm selection cannot retry with another `G`.
- **ROUTE-SELECTION-DIAGNOSTIC.** The kernel may return structured mismatch evidence sufficient to construct static/runtime/reflection diagnostics without changing the selection result.

## 4. Dynamic generic resolution

Dynamic resolution remains a two-phase operation:

```text
effective route
    ↓
shared Dynamic-G inference
    ↓
fixed-G RouteInstantiation
    ↓
shared arm selection
```

A reflected Dynamic resolution must not use a special reflection-only inference path.

## 5. Rest declarations

Preserve symbolic rest behavior and add:

- **ROUTE-REFLECT-REST-ONCE.** Reflection stores/observes one rest declaration once rather than expanding all accepted exact selectors.
- **ROUTE-REFLECT-REST-EXACT.** When a rest declaration resolves an exact selector, the resulting semantic/executable route retains that exact selector. Rest shape is declaration metadata.
- **ROUTE-REFLECT-EXACT-FIRST.** Reflection uses the same exact-selector-before-rest phase order as dispatch.

## 6. `Proceed` and route identity

Add:

- **ROUTE-PROCEED-NOT-ARM-ID.** A selected/intercepted `ResolvedRouteArmKey` may be retained as provenance, but `Proceed` execution must not directly invoke it as the continuation target. Proceed starts a new target send and performs target route selection again.
- **ROUTE-PROCEED-MONOTONE.** A target-selected stricter arm must return within the source `Arm::Result` contract under existing route monotonicity/result covariance laws.

## 7. World semantics

Existing world rules remain authoritative. Clarify:

```text
DynamicRoute / Method snapshot
    freezes the acquired executable route slice/world observation

Proceed
    captures the latest compatible world at every call
```

Both behaviors are derived from the same immutable published-world architecture; they are intentionally different APIs.

## 8. Caching

Route-selection caches may retain selected-arm verdicts only under guards already sufficient to fix:

- captured world;
- exact receiver/specialization facts on which the route depends;
- fixed/inferred `G`;
- every discriminating runtime argument `TypeId` observation.

Reflection may reuse those planner products but must not expose mutable cache identity as semantic reflection data.

## 9. Invariants

| ID | Statement |
|---|---|
| ROUTE-DECLARED-ARM-ID | admitted declared arms have stable semantic identities independent of heap/body addresses. |
| ROUTE-RESOLVED-ARM-KEY | exact/rest specialization pairs declaration identity with the requested exact selector. |
| ROUTE-ARM-CONTRACT | arm identity denotes an admitted callable contract. |
| ROUTE-ARM-SHARED-BODY | multiple arm contracts may share an implementation body. |
| ROUTE-DESC-SET | one visible exact selector route reflects as one route-set descriptor. |
| ROUTE-DESC-ARM | one arm descriptor carries no invocation authority. |
| ROUTE-DESC-TYPE | route-set descriptors project canonical callable route types. |
| ROUTE-SELECTION-AUTHORITY | dispatch, proxy selection, and reflection share arm selection. |
| ROUTE-SELECTION-WORLD | one selection reads one captured world only. |
| ROUTE-SELECTION-FIXED-G | fixed-G selection never retries another instantiation. |
| ROUTE-REFLECT-REST-ONCE | rest declarations are represented once. |
| ROUTE-REFLECT-REST-EXACT | rest-backed resolution retains exact selector identity. |
| ROUTE-REFLECT-EXACT-FIRST | reflection preserves exact-before-rest resolution order. |
| ROUTE-PROCEED-NOT-ARM-ID | proceed does not invoke captured arm identity directly. |
| ROUTE-PROCEED-MONOTONE | target reselection remains within source arm result contract. |
