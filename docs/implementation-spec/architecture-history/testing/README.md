# Testing architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative implementation architecture for the Telos NEXT testing design**, revised 2026-11-21.

This directory specifies how the compiler, module/package system, artifact layer,
runtime, testkit, source-test machinery, and Archon compose to realize
[../../next/testing/](../../../spec/next/testing/README.md).

It does not replace the normative testing specification. An architecture rule
must not silently change package semantics, module membership, attribute
semantics, reflection authority, dispatch semantics, or artifact portability.

## 1. Scope

This architecture covers:

- effective package test topology and manifest/module integration;
- unit-test target variants and integration-root discovery;
- target/module/test identity and selection projections;
- static registration projection into artifact catalogs;
- stable logical TestId versus artifact-local execution identity;
- private generated execution entries;
- WorkspaceTestCatalog formation and TestPlan freezing;
- the versioned Archon-to-runtime execution request;
- runtime and source-test execution lanes;
- concurrency, isolation, timeout/crash attribution, and restart containment;
- structured event transport and reporting boundaries;
- migration from explicit Suite/Harness and runtime reflection discovery.

It does not prescribe Rust crate names, VM object layouts, binary encoding
details, scheduler data structures, or exact CLI parser structure except where a
normative owner constrains observable behavior.

## 2. Normative owners

| Domain | Owner |
|---|---|
| common testing semantics | [../../next/testing/](../../../spec/next/testing/README.md) |
| target/discovery semantics | [../../next/testing/targets-and-discovery.md](../../../spec/next/testing/targets-and-discovery.md) |
| manifest testing contract | [../../next/testing/manifest-integration.md](../../../spec/next/testing/manifest-integration.md) |
| identity/selection semantics | [../../next/testing/identity-and-selection.md](../../../spec/next/testing/identity-and-selection.md) |
| registration semantics | [../../next/testing/registration.md](../../../spec/next/testing/registration.md) |
| catalog/planning semantics | [../../next/testing/catalog-and-planning.md](../../../spec/next/testing/catalog-and-planning.md) |
| fixture/context semantics | [../../next/testing/fixtures-and-context.md](../../../spec/next/testing/fixtures-and-context.md) |
| runtime execution semantics | [../../next/testing/execution.md](../../../spec/next/testing/execution.md) |
| source testing | [../../next/testing/compile-time-testing.md](../../../spec/next/testing/compile-time-testing.md) |
| Archon semantics | [../../next/testing/archon.md](../../../spec/next/testing/archon.md) |
| attributes | [../../next/attributes/](../../../spec/next/attributes/README.md) |
| typed dispatch/reflection authority | [../typed-dispatch/](../typed-dispatch/README.md) |
| package/module physical model | owning package/module specifications |
| portable artifact encoding | compiler artifact specifications |

## 3. Documents

| Document | Architectural ownership |
|---|---|
| [terminology.md](terminology.md) | canonical cross-subsystem testing vocabulary |
| [invariants.md](invariants.md) | global architecture invariants |
| [implementation-map.md](implementation-map.md) | current implementation and compatibility bridges |
| [manifest-module-integration.md](manifest-module-integration.md) | effective tests world and telos-modules integration |
| [topology-discovery.md](topology-discovery.md) | package/target/module discovery architecture |
| [identity-selection.md](identity-selection.md) | stable identity, display projection, filter/history architecture |
| [registration-catalog.md](registration-catalog.md) | declaration registration and catalog projection |
| [artifacts.md](artifacts.md) | stable IDs, target catalogs, private entry tables |
| [plan-runtime-protocol.md](plan-runtime-protocol.md) | versioned host-to-runtime selected-entry request |
| [planning-execution.md](planning-execution.md) | planning, direct invocation and terminal accounting |
| [concurrency-isolation.md](concurrency-isolation.md) | scheduler, deterministic seeds, isolation and containment |
| [source-testing.md](source-testing.md) | compiler/source lane architecture |
| [orchestration.md](orchestration.md) | Archon workspace orchestration and scheduling |
| [compatibility-migration.md](compatibility-migration.md) | mixed-mode bridges and retirement rules |
| [verification.md](verification.md) | required cross-layer certification |

## 4. Required dependency direction

~~~text
workspace/package model
        |
effective test-world + target topology
        |
canonical target module graph
        |
canonical declarations
        |
frozen test registrations
        |
target artifact catalog + private entries
        |
WorkspaceTestCatalog
        |
TestPlan
        |
versioned execution request / source plan
        |
execution / supervision
        |
structured events and outcomes
        |
reporting / history
~~~

Source fixtures join at WorkspaceTestCatalog and do not pass through runtime
artifact production.

## 5. Architecture-rule ownership

Rules beginning ARCH-TEST- are owned by this directory. TEST-* semantic rules
remain owned by ../../next/testing/.

Architecture pages may cite TEST-* rules but must not redefine them.

## 6. Change discipline

A testing architecture change is ratification-significant when it changes:

1. which subsystem determines target or module membership;
2. effective tests-world derivation or target-root discovery;
3. stable target/test identity;
4. the separation of descriptor and execution authority;
5. whether static listing requires program execution;
6. where plan selection occurs;
7. the host-to-runtime selected-entry protocol;
8. whether runtime reflection is authoritative for static tests;
9. visibility relationship of unit versus integration testing;
10. source/runtime lane composition;
11. abnormal termination attribution or deterministic seed semantics.

Representation-only changes preserving these invariants remain implementation
choices.
