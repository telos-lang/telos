# Testing architecture invariants

Status: **authoritative testing architecture invariants for Telos NEXT**, established 2026-11-21.

## Topology

- **ARCH-TEST-PACKAGE-TARGET-SEPARATION.** Package identity and executable
  test-target identity remain distinct.

- **ARCH-TEST-MODULE-TARGET-SEPARATION.** Module identity does not imply a test
  target. A target may contain many modules.

- **ARCH-TEST-GRAPH-AUTHORITY.** The ordinary compiler/module graph is the sole
  authority for module membership once a target root is known. Archon does not
  build a competing production-module graph from raw filesystem scanning.

- **ARCH-TEST-REGISTRATION-NONSTRUCTURAL.** Test registration annotates an
  existing canonical declaration and cannot create package, target, module, or
  source reachability.

- **ARCH-TEST-UNIT-INTERNAL.** A unit-test variant is derived from the
  production target's own module/semantic world rather than from an external
  import of that target.

- **ARCH-TEST-INTEGRATION-EXTERNAL.** Integration targets consume the package
  through ordinary external visibility and do not receive testing-specific
  private access.

## Catalog and authority

- **ARCH-TEST-DESCRIPTOR-NONEXECUTABLE.** RuntimeTestDescriptor and reflected
  testing metadata remain descriptive and do not grant arbitrary invocation.

- **ARCH-TEST-ID-ENTRY-SEPARATION.** Stable TestId, ArtifactIdentity, and
  TestEntryId remain distinct identities with distinct lifetimes.

- **ARCH-TEST-CATALOG-BEFORE-RUN.** Static test enumeration does not require
  test body execution or general runtime reflection.

- **ARCH-TEST-STATIC-NO-REFLECTION-DISCOVERY.** General reflection may observe
  test metadata but cannot define the canonical static runner topology.

## Planning and execution

- **ARCH-TEST-PLAN-BEFORE-RUN.** Static test selection is frozen before entry
  invocation. Runtime execution consumes the plan rather than rediscovering
  eligible tests.

- **ARCH-TEST-ENTRY-FAIL-CLOSED.** A planned entry is validated against its
  artifact generation and logical TestId before invocation.

- **ARCH-TEST-DYNAMIC-NONSTATIC.** Runtime-created children cannot mutate the
  frozen static artifact catalog or become independently preplanned after
  execution has begun.

- **ARCH-TEST-INFLIGHT-ATTRIBUTION.** If containment fails after TestStarted,
  the supervising host attributes the abnormal termination to that exact
  in-flight test instance.

## Source/runtime composition

- **ARCH-TEST-SOURCE-RUNTIME-LANES.** Source and runtime tests may use distinct
  physical execution engines while sharing logical catalog selection, identity,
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
