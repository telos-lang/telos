# Implementation Plan — Typed Dispatch Capability and Route Reflection Refinement

**Status:** Proposed implementation plan.
**Program:** Telos NEXT dispatch/interception/reflection refinement.
**Scope:** Implement the semantic amendments in this packet without reimplementing already-ratified typed dispatch or route-set semantics.

## 1. Objective

Deliver the following architecture as one coherent implementation:

```text
CallKey
  ├── Call evidence
  ├── RouteArm evidence
  └── Intercepted evidence

shared fixed-G / Dynamic-G route-resolution kernel

canonical route/call-key descriptors

frozen executable DynamicRoute/MethodTable reflection

Proceed capability + typed Intercept/Transform delivery

named immutable allocation-optional reflection views

portable artifact support and complete migration
```

The implementation must not create a parallel dispatch system for reflection or interception.

## 2. Ratified semantic foundations to preserve

The following items are ratified language requirements. Their status in the current source is recorded in [`CURRENT-SOURCE-MAP.md`](CURRENT-SOURCE-MAP.md); listing a rule here does not imply that its implementation already exists.

Do not redo or reinterpret:

- exact selector identity;
- surface exact/rest phase ordering;
- `Applies` / `RouteFor` / `ResultFor` semantics;
- route admission, disjointness, least-arm selection, monotonicity, canonical ordering;
- dispatch-world immutability and atomic publication;
- caller result contracts and runtime result checks;
- `Method` exact invocation semantics;
- proxy generated-type identity, finality bypass, sacred selectors, creator authority;
- no-erasure typed interception;
- rest declarations as symbolic single declarations.

This program reuses the typed-route semantic and VM layers where they exist, and implements the missing call-key evidence, shared reflection/dispatch planning, interception, and route-reflection structure.

## 3. Work packages

| Stage | Document | Outcome |
|---|---|---|
| I1 | `I1-call-capability-evidence.md` | `RouteArm` / revised `Intercepted` evidence; canonical `CallKey` reification foundation |
| I2 | `I2-route-resolution-kernel.md` | one fixed-G and Dynamic-G selection authority used by dispatch/reflection/proxies |
| I3 | `I3-route-reflection-descriptors.md` | `RouteArmDescriptor`, `RouteSetDescriptor`, origin model, immutable descriptor views |
| I4 | `I4-executable-route-reflection.md` | `DynamicRoute`, route-aware `MethodTable`, phase-preserving resolution |
| I5 | `I5-interception-runtime.md` | `Proceed` capability semantics, exact witness delivery, frame-local/escape promotion, site rebasing |
| I6 | `I6-artifacts-and-migration.md` | artifact inventory, minimal necessary schema delta, source/API migration, regenerated Universe |
| I7 | `I7-certification.md` | semantic, differential, allocation, artifact, performance, and authority certification |

## 4. Dependency graph

```text
I1 Call/arm evidence
        │
        ▼
I2 shared route kernel
        │
        ▼
I3 canonical descriptors + named views
        │
   ┌────┴────┐
   ▼         ▼
I4 executable   I5 interception
reflection      runtime/public API
   │         │
   └────┬────┘
        ▼
I6 artifact inventory + minimal migration
        │
        ▼
I7 certification
```

I4 and I5 are parallel consumers once I3 exposes the shared descriptor/view substrate. I6 artifact inventory may begin earlier, but bytes/schema changes are frozen only after the inventory proves they are necessary and `CallableOriginDescriptor` public cases are settled.

## 5. Critical sequencing rule

Do **not** implement `DynamicRoute.resolve`, proxy handler delivery, or a new reflective `MethodTable.resolve` by iterating signatures directly before I2 exists.

I2 is the technical center. Every later consumer must call/project the same selection authority.

## 6. Change isolation

Prefer changes in this order:

1. semantic model/evidence with no behavior change;
2. shared internal route-resolution API while keeping old callers as adapters;
3. descriptor types and reflection projections;
4. executable reflection API migration;
5. interception public/runtime migration;
6. artifact format and generated Universe update;
7. delete compatibility/dead paths only after differential tests pass.

This minimizes the interval during which two algorithms can disagree.

## 7. Open-decision gates

### Gate O1 — forwarding placement

Before final typed-interception source migration, decide `OPEN-FORWARD-PLACEMENT`. Until then preserve `Invocation.forward(to:)` and its live-send semantics.

### Closed gate — logical view public form

The packet proposes named immutable native primitive reflection-view types. Their wrapper identity is nonsemantic and their backing may be allocation-free. Once adopted by the normative owners, no further public-container decision blocks I3/I5.

### Closed gate — proceed sealing / fixed-G failure / origin canonicality

The proposal makes `Proceed` compiler/VM-owned sealed authority, gives fixed-G reflection a `GenericInstantiationFailure`, and excludes viewer-sensitive origin metadata from canonical route descriptors. Implementations and tests must preserve these decisions after adoption.

### Gate O3 — callable origin cases

Before artifact schema freeze, inventory all callable ownership origins and ratify `CallableOriginDescriptor` cases.

### Gate O4 — compatibility aliases

Before corpus migration, decide whether old public names receive temporary aliases/deprecations or migrate atomically.

## 8. Verification strategy during development

Every stage must add tests before deleting/replacing the old path.

Use differential assertions where possible:

```text
old send result / selected arm
    ==
new shared-kernel send result / selected arm
```

then:

```text
new send selected arm
    ==
reflective DynamicRoute selected arm
    ==
proxy exposed-arm selection
```

For Dynamic calls also compare inferred `G` and failure class.

## 9. Diagnostic preservation

Refactoring selection into a kernel must preserve or improve:

- source-facing route candidate diagnostics;
- no-admitting-arm expected type unions;
- generic inference diagnostics;
- exact/rest declaration provenance;
- `TypeError` versus terminal miss behavior;
- result-type mismatch sites.

A shared kernel should return structured internal evidence rather than pre-rendered strings.

## 10. Performance constraints

Existing route-set constraints remain:

- no allocation on a selection cache hit;
- no tests of nondiscriminating slots;
- world-guarded caches;
- exact specialization recovery without a universal per-value word;
- rest declarations not expanded.

New constraints:

- descriptor/view enumeration must not require O(n) language allocations merely to expose n elements;
- nonescaping no-op interception should have zero mandatory heap allocations for argument pack, message, invocation wrapper, and proceed wrapper;
- route reflection must not rebuild the route planner per query;
- frozen executable snapshots must pin/share compact immutable backing rather than deep-copying whole worlds by default.

## 11. Repository areas expected to change

The current source owners and existing/missing boundaries are listed in [`CURRENT-SOURCE-MAP.md`](CURRENT-SOURCE-MAP.md). The proposal expects changes across:

```text
telos-semantic/
  type representation / conformance derivation
  route application and generic inference
  expression/send checking

telos-core/
  compiler lowering
  VM dispatch
  artifact encode/decode/validation
  reflection primitives
  universe bootstrap/core classes

packages/universe/
  typing/reflection declarations
  callable/method declarations
  proxy/interception declarations
  generated artifacts

tests/
  semantic/type tests
  VM dispatch tests
  reflection tests
  artifact roundtrip tests
  proxy/interception tests
  performance/allocation probes
```

Do not assume the path names above are exhaustive; the implementation spec requires source inventory at each stage.

## 12. Stage completion policy

A stage is complete only when:

1. its semantic acceptance tests pass;
2. its compatibility/differential tests pass;
3. no temporary parallel authority remains unless explicitly documented for the next stage;
4. documentation invariants match implementation names;
5. generated artifacts, if touched, are regenerated and validated;
6. benchmark gates required by that stage are recorded.

## 13. Final closure criteria

The program closes only when all of the following hold:

- no user path can fabricate `RouteArm` / `Intercepted` evidence or `Proceed` continuation authority;
- all live route selection consumers use the shared selection authority;
- all ground `CallKey`s reify canonically;
- semantic route descriptors and executable methods are distinct in API and runtime representation;
- `DynamicRoute` resolution agrees with dispatch including explicit fixed-G instantiation failure, Dynamic inference failure, no-arm, and selected phases;
- proceed uses fresh live target sends and never exact-arm continuation invocation;
- stacked proxy site rebasing is tested;
- named reflection views do not leak authority or dangle across publication; canonical route identity is unchanged by viewer-only origin visibility;
- portable artifacts contain no live view/world/frame identity;
- old deprecated/parallel APIs are removed or explicitly retained by ratified compatibility policy;
- VM/Wren and new proxy/reflection microbenchmarks satisfy the accepted regression budget.
