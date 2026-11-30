# Telos NEXT — Typed Dispatch, Interception, and Route Reflection Specification Packet

**Authority update (2026-11-30):** Historical design input, not a current architecture owner. Consult [canonical architecture](../../../../../spec/arch/typed-dispatch/README.md) and [dispatch semantics](../../../../../spec/lang/dispatch/README.md). Source maps and plans in this packet are historical snapshots, not current certification. Unadopted amendments remain proposals.

**Status:** Proposed specification packet. Its locally auditable normative baseline is the ratified material linked below; the originating `TELOS-NEXT.md` and the named attached analysis are not present in this checkout.

**Purpose:** Refine the already-ratified Telos NEXT dispatch/interception/reflection model without replacing its semantic core. This packet introduces an explicit capability algebra for call keys and interception, a three-layer route-reflection architecture, immutable allocation-optional reflection views, corresponding normative amendments, and an implementation/certification program.

## 1. Authority model

This packet deliberately distinguishes three kinds of document:

1. **Architecture documents** explain cross-cutting relationships and ownership boundaries. They do not supersede the normative owner of a language rule.
2. **Normative amendment documents** contain proposed replacement/additional text for the existing Telos NEXT specifications. Once adopted, their rules belong in those owning specifications.
3. **Implementation documents** prescribe implementation sequencing, internal responsibilities, acceptance gates, migration constraints, and certification. They do not define new surface semantics independently.

The existing normative owners remain:

| Area | Normative owner |
|---|---|
| surfaces, call keys, `Call`, `Applies`, `Rekey` | [`surfaces.md`](../../../../../spec/lang/dispatch/surfaces.md) |
| send semantics, call-site contracts, Dynamic boundary behavior | [`typed-dispatch.md`](../../../../../spec/lang/dispatch/typed-dispatch.md) |
| route sets, fixed-`G` route selection, dispatch worlds | [`route-sets.md`](../../../../../spec/lang/dispatch/route-sets.md) |
| total reification and `TypeDescriptor` | [`reified-types.md`](../../../../../spec/lang/reflection/runtime-typing.md) |
| descriptor values and `Behavior` reflection | [`reflection.md`](../../../../../spec/lang/reflection/runtime-typing.md) |
| exact executable methods and method tables | [`methods.md`](../../../../../spec/lang/dispatch/callable-reflection.md) |
| families and executable snapshots | [`families.md`](../../../../../spec/lang/dispatch/typed-callables.md) |
| typed interception, proxies, continuation authority | [`typed-interception.md`](../../../../../spec/lang/dispatch/typed-interception.md) |
| viewer/authority rules | [`reflection-authority.md`](../../../../../spec/lang/reflection/authority.md) |

## 2. Packet contents

### Architecture

- [`dispatch-capability-architecture.md`](dispatch-capability-architecture.md)
- [`route-reflection-architecture.md`](route-reflection-architecture.md)
- [`reflection-views-and-snapshots.md`](reflection-views-and-snapshots.md)

### Proposed normative amendments

- [`surfaces-route-arm-amendment.md`](surfaces-route-arm-amendment.md)
- [`typed-interception-capability-amendment.md`](typed-interception-capability-amendment.md)
- [`typed-dispatch-route-resolution-amendment.md`](typed-dispatch-route-resolution-amendment.md)
- [`route-sets-reflection-amendment.md`](route-sets-reflection-amendment.md)
- [`reified-types-call-key-amendment.md`](reified-types-call-key-amendment.md)
- [`reflection-route-descriptors-amendment.md`](reflection-route-descriptors-amendment.md)
- [`methods-dynamic-route-amendment.md`](methods-dynamic-route-amendment.md)
- [`families-authority-cross-amendment.md`](families-authority-cross-amendment.md)

### Implementation program

- [`PLAN.md`](PLAN.md)
- [`I1-call-capability-evidence.md`](I1-call-capability-evidence.md)
- [`I2-route-resolution-kernel.md`](I2-route-resolution-kernel.md)
- [`I3-route-reflection-descriptors.md`](I3-route-reflection-descriptors.md)
- [`I4-executable-route-reflection.md`](I4-executable-route-reflection.md)
- [`I5-interception-runtime.md`](I5-interception-runtime.md)
- [`I6-artifacts-and-migration.md`](I6-artifacts-and-migration.md)
- [`I7-certification.md`](I7-certification.md)

### Verification

- [`VERIFICATION.md`](VERIFICATION.md)
- [`CURRENT-SOURCE-MAP.md`](CURRENT-SOURCE-MAP.md)
- [`IMPLEMENTATION-STATUS.md`](IMPLEMENTATION-STATUS.md)

## 3. Core architecture

The proposed public capability relation is:

```text
Call<S>
  └── RouteArm<S>
        └── Intercepted<S>

Proceed<S, Arm>
    authority to continue one selected source-arm contract by a new live target send

Invocation<S, Site, Arm>
    typed interception context
    + compiler/runtime-owned Proceed<S, Arm> capability

Intercept<S>
    non-transforming typed handler

Transform<S, T>
    surface-transforming typed handler
```

Reflection mirrors this decomposition without collapsing semantic types into executable handles:

```text
Type-level / structural
────────────────────────────────
CallKey<S, Sel, G, A>
callable arm type
route-set intersection type

Semantic descriptors
────────────────────────────────
CallKeyDescriptor
RouteArmDescriptor
RouteSetDescriptor
SurfaceEntry

Executable snapshots
────────────────────────────────
Method
DynamicMethod
DynamicRoute
MethodFamily
MethodTable
```

The central rule is:

> Traits express capability and static relationships. Descriptors reflect semantic contracts. `Method`-family values reflect executable implementations. None of those layers substitutes for another.

## 4. Decisions this packet makes

This packet proposes the following architectural decisions for ratification:

- add compiler-derived `RouteArm<S>` between `Call<S>` and `Intercepted<S>`;
- make `Proceed<S, Arm>` a capability trait rather than semantically requiring a primitive `Function` subclass;
- make `Invocation<S, Site, Arm>` provide the `Proceed<S, Arm>` capability while retaining ergonomic `inv.proceed(...)` syntax;
- rename `Interceptor<S>` to `Intercept<S>` and `Transformer<S,T>` to `Transform<S,T>`, with the handler selector `intercept`;
- distinguish `RouteArmDescriptor` from `RouteSetDescriptor`;
- make a `SurfaceEntry` contain one semantic route set rather than exposing the route primarily as a flat pack of arm descriptors;
- add canonical `CallKey` reification;
- make route-aware `DynamicRoute` the principal executable reflection abstraction for one resolved selector route;
- require normal dispatch and reflection to share one route-resolution authority;
- use named immutable native primitive reflection-view types whose backing may be non-allocating;
- distinguish canonical semantic backing from frozen executable-world backing;
- preserve phase-distinct reflective failures: selector absence, invalid fixed generic instantiation, Dynamic generic inference failure, no admitting arm, selected arm;
- keep canonical route-contract descriptors authority-independent by projecting callable origin separately;
- make `Proceed<S,Arm>` a sealed compiler/VM-owned authority relation that ordinary source cannot implement;
- distinguish `DeclaredRouteArmId` from exact/rest-specialized `ResolvedRouteArmKey`.

## 5. Closed and deliberately open decisions

### Closed within this proposal

These decisions are settled for this packet's proposed design. They do not become normative language rules until the amendments are adopted by their owning specifications.

| ID | Disposition |
|---|---|
| CLOSED-PROCEED-SEALING | `Proceed<S,Arm>` is sealed compiler/VM-owned continuation authority; ordinary user `impl` is rejected. |
| CLOSED-FIXED-G-FAILURE | `DynamicRoute.resolve` reports `GenericInstantiationFailure` separately from `NoAdmittingArm`. |
| CLOSED-VIEW-SURFACE | Public reflection sequences use named immutable native primitive `*View` types with nonsemantic wrapper identity and allocation-optional backing. |
| CLOSED-DYNAMIC-ROUTE-CATEGORY | `DynamicRoute` is a native primitive reflection class; its object identity is not semantic route identity. |
| CLOSED-ORIGIN-CANONICALITY | Canonical `RouteArmDescriptor` contains contract data only; viewer-sensitive origins are projected separately via `SurfaceEntry.origins`. |
| CLOSED-ARM-IDENTITY | Internal stable `DeclaredRouteArmId` is distinct from selector-specialized `ResolvedRouteArmKey`. |

### Still deliberately open

| ID | Question | Required before |
|---|---|---|
| OPEN-FORWARD-PLACEMENT | Keep `Invocation.forward(to:)`, move forwarding to a separate capability, or remove it with an explicit replacement? Existing semantics are preserved until decided. | final `typed-interception.md` adoption |
| OPEN-ORIGIN-SUM | Exact public cases/payloads of `CallableOriginDescriptor`. Origin placement/canonicality is already settled. | artifact/source provenance API freeze |
| OPEN-COMPAT-ALIASES | Whether old `Interceptor`, `Transformer`, `around`, and `RouteDescriptor` names receive migration aliases. | source migration |
| OPEN-PROCEED-REP | Physical representation of escaping/non-escaping proceed authority. | runtime implementation only; not a semantic blocker |

## 6. Non-goals

This packet does not:

- create a second dispatch mechanism;
- add runtime pattern search to typed families;
- make route-arm evidence user-implementable;
- make `Proceed` exact-method invocation;
- freeze an interception-time `DispatchWorld` into an escaping proceed capability;
- turn `Invocation.message` into the handler API;
- persist materialized reflection objects in artifacts;
- expose proxy targets, continuation captures, world pointers, or route-head implementation pointers through reflection;
- require language heap allocation for reflection collections or nonescaping interception.

## 7. Implementation dependency spine

```text
surfaces / CallKey
        │
        ▼
RouteArm / Intercepted evidence
        │
        ▼
shared route-resolution kernel
        │
        ▼
canonical descriptors + named views
        │
   ┌────┴────┐
   ▼         ▼
DynamicRoute /    typed interception /
MethodTable       Proceed runtime
   │         │
   └────┬────┘
        ▼
artifact inventory + minimal migration
        │
        ▼
certification
```

`reflection-authority.md` applies across every reflection edge. `DispatchWorld` provides frozen backing to executable snapshots while every new `Proceed` send captures the latest compatible world at its own send boundary.

## 8. Adoption discipline

The architecture documents should be reviewed first. Normative amendments may then be merged into their owning Telos NEXT specifications. Implementation work should not begin from public API sketches alone: `I2-route-resolution-kernel.md` must be treated as the technical center so reflection, Dynamic sends, proxies, and ordinary route selection cannot drift into separate algorithms. For the current source boundary, see [`CURRENT-SOURCE-MAP.md`](CURRENT-SOURCE-MAP.md) and [`IMPLEMENTATION-STATUS.md`](IMPLEMENTATION-STATUS.md).
