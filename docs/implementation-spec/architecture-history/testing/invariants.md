# Testing architecture invariants

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative testing architecture invariants for Telos NEXT**, revised 2026-11-21.

## Topology

- **ARCH-TEST-PACKAGE-TARGET-SEPARATION.** Package identity and executable
  test-target identity remain distinct.

- **ARCH-TEST-MODULE-TARGET-SEPARATION.** Module identity does not imply a test
  target. A target may contain many modules.

- **ARCH-TEST-EFFECTIVE-WORLD-ONE-AUTHORITY.** Authored/default tests-world
  configuration is normalized once by package/module infrastructure and
  consumed by Archon, compiler, LSP, and discovery; each tool does not derive a
  private tests namespace/path.

- **ARCH-TEST-GRAPH-AUTHORITY.** The ordinary compiler/module graph is the sole
  authority for module membership once a target root is known.

- **ARCH-TEST-REGISTRATION-NONSTRUCTURAL.** Test registration annotates an
  existing canonical declaration and cannot create package, target, module, or
  source reachability.

- **ARCH-TEST-UNIT-INTERNAL.** A unit-test variant is derived from the
  production target's own module/semantic world rather than from an external
  import of that target.

- **ARCH-TEST-INTEGRATION-EXTERNAL.** Integration targets consume the package
  through ordinary external visibility and do not receive testing-specific
  private access.

## Identity and catalog authority

- **ARCH-TEST-TARGET-IDENTITY-STRUCTURED.** Test target identity is package +
  target role/name, never an entry-module string or output filename.

- **ARCH-TEST-DESCRIPTOR-NONEXECUTABLE.** RuntimeTestDescriptor and reflected
  testing metadata remain descriptive and do not grant arbitrary invocation.

- **ARCH-TEST-ID-ENTRY-SEPARATION.** Stable TestId, ArtifactIdentity,
  TestEntryId, and TestInstanceIdentity remain distinct identities with distinct
  lifetimes.

- **ARCH-TEST-CATALOG-BEFORE-RUN.** Static test enumeration does not require
  test body execution or general runtime reflection.

- **ARCH-TEST-STATIC-NO-REFLECTION-DISCOVERY.** General reflection may observe
  test metadata but cannot define canonical static runner topology.

## Planning and execution

- **ARCH-TEST-PLAN-BEFORE-RUN.** Static test selection is frozen before entry
  invocation. Runtime execution consumes the plan.

- **ARCH-TEST-REQUEST-SELECTED-ONLY.** The final direct-entry runtime request
  communicates selected entries; it does not depend on guest-side string
  filters/deselection to reconstruct the plan.

- **ARCH-TEST-ENTRY-FAIL-CLOSED.** A planned entry is validated against its
  artifact generation and logical TestId before invocation.

- **ARCH-TEST-DYNAMIC-NONSTATIC.** Runtime-created children cannot mutate the
  frozen static artifact catalog or become independently preplanned after
  execution begins.

- **ARCH-TEST-INFLIGHT-ATTRIBUTION.** If containment fails after TestStarted,
  the supervising host attributes abnormal termination to that exact instance.

## Determinism and concurrency

- **ARCH-TEST-SEED-NONORDERED.** Test-instance seed derivation uses stable
  identity and ordinal, never scheduler position or completion order.

- **ARCH-TEST-CONTEXT-ISOLATED.** Per-test context, output attribution, and
  cleanup registration remain associated with the exact TestInstance under
  parallel execution.

- **ARCH-TEST-ISOLATION-NONSEMANTIC-ID.** Changing VM/process isolation policy
  does not change stable TestId.

## Source/runtime composition

- **ARCH-TEST-SOURCE-RUNTIME-LANES.** Source and runtime tests may use distinct
  physical execution engines while sharing catalog selection, identity,
  history, and reporting.

- **ARCH-TEST-SOURCE-PRE-ARTIFACT.** Source-test discovery never depends on a
  successful runtime artifact.

## Events and reporting

- **ARCH-TEST-EVENT-TYPED.** Structured event meaning exists independently of
  host wire encoding or stdout rendering.

- **ARCH-TEST-REPORTER-NONSEMANTIC.** Reporter choice cannot change selection,
  execution, identity, or test truth.

## Dependency rule

- **ARCH-TEST-NO-SECOND-ONTOLOGY.** Archon/testkit adapters may project package,
  module, declaration, source, and callable identities but may not define
  competing identities for those domains.
