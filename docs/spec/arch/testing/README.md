# Testing architecture

Status: **authoritative implementation architecture for the Telos NEXT testing design**, established 2026-11-21.

This directory specifies how the compiler, module/package system, artifact layer,
runtime, testkit, source-test machinery, and Archon compose to realize
../../next/testing/.

It does not replace the normative testing specification. An architecture rule
must not silently change package semantics, module membership, attribute
semantics, reflection authority, dispatch semantics, or artifact portability.
If an architectural requirement conflicts with an owning semantic
specification, the owning semantic specification must be amended explicitly.

## 1. Scope

This architecture covers:

- effective package test topology;
- unit-test target variants and integration-test root discovery;
- the boundary between target discovery, module discovery, and registration;
- static registration projection into artifact catalogs;
- stable logical test identity versus artifact-local execution identity;
- private generated execution entries;
- WorkspaceTestCatalog formation and TestPlan freezing;
- runtime and source-test execution lanes;
- supervision, timeout/crash attribution, and restart containment;
- structured event transport and reporting boundaries;
- migration from explicit Suite/Harness and runtime reflection discovery.

It does not prescribe Rust crate names, VM object layouts, binary encoding
details, scheduler implementation, or exact CLI parser structure except where a
normative owner already constrains observable behavior.

## 2. Normative owners

| Domain | Owner |
|---|---|
| common testing semantics | ../../next/testing/ |
| target/discovery semantics | ../../next/testing/targets-and-discovery.md |
| registration semantics | ../../next/testing/registration.md |
| catalog/planning semantics | ../../next/testing/catalog-and-planning.md |
| runtime execution semantics | ../../next/testing/execution.md |
| source testing | ../../next/testing/compile-time-testing.md |
| Archon semantics | ../../next/testing/archon.md |
| attributes | ../../next/attributes/ |
| typed dispatch/reflection authority | ../../lang/dispatch/ and ../typed-dispatch/ |
| package/module physical model | owning package/module specifications |
| portable artifact encoding | compiler artifact specifications |

## 3. Documents

| Document | Architectural ownership |
|---|---|
| terminology.md | canonical cross-subsystem testing vocabulary |
| invariants.md | global architecture invariants |
| implementation-map.md | current implementation and compatibility bridges |
| topology-discovery.md | package/target/module discovery architecture |
| registration-catalog.md | declaration registration and catalog projection |
| artifacts.md | stable IDs, target catalogs, private entry tables |
| planning-execution.md | planning, direct invocation, supervision |
| source-testing.md | compiler/source lane architecture |
| orchestration.md | Archon workspace orchestration and scheduling |
| verification.md | required cross-layer certification |

## 4. Required dependency direction

~~~text
workspace/package model
        |
effective test-target topology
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
execution / source lane / supervision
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
2. the separation of descriptor and execution authority;
3. stable versus artifact-local identity;
4. whether static listing requires program execution;
5. where plan selection occurs;
6. whether runtime reflection is authoritative for static tests;
7. visibility relationship of unit versus integration testing;
8. source/runtime lane composition;
9. abnormal termination attribution.

Representation-only changes preserving these invariants remain implementation
choices.
