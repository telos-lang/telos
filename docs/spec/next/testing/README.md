# Testing for Telos NEXT

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

This subtree specifies the common testing architecture for Telos. It owns
source-level test registration, stable test identity, frozen test catalogs,
compiler-assisted assertions, structured runtime events, execution planning,
isolation, testing reflection, compile-time tests, typed test doubles, and
Archon orchestration.

Property-based testing is specified separately under
[`hypothesis/`](hypothesis/README.md). The nested subtree owns the authoring and
runtime semantics of `packages/hypothesis`; it does not redefine the common
testing runtime.

The intended repository placement is:

```text
docs/spec/next/testing/
```

## 1. Design principle

A test is an ordinary typed Telos declaration that is **statically registered**
as a test. Registration refers to a canonical declaration that already exists;
it does not create selectors, route arms, fields, components, associated types,
or nominal conformances.

The architecture is:

```text
compiler
    declaration formation
    attribute applicability
    TestId / SourceIdentity
    assertion source capture
    frozen registrations
    runtime execution table
    artifact test catalog
          |
          v
testkit
    common assertions
    fixtures / TestContext
    structured TestEvent production
          |
          +-----------------------+
          |                       |
          v                       v
     hypothesis               other libraries
     generation/search        snapshots/domain tests
     replay/shrink
          |
          +-----------------------+
                     |
                     v
                  Archon
    discovery, catalog loading
    filtering and TestPlan creation
    scheduling, isolation, replay
    reporting and persistence routing
```

A Hypothesis property is one specialized test kind. Hypothesis is not a second
runner.

## 2. Relationship to existing Telos specifications

This proposal composes with the candidate attribute model and the accepted
dispatch/reflection model.

The following boundaries are load-bearing:

- current outer attribute arguments are positional; rich configuration is
  passed through ordinary nested value construction;
- `RegistrationDerive` publishes typed framework records for canonical existing
  declarations;
- attributes cannot synthesize arbitrary structural members or conformances;
- reflection is observational and is not declaration-mutation or hidden
  invocation authority;
- typed test doubles reuse accepted `Intercept<S>`,
  `Invocation<S, Site, Arm>`, and `Proxy<S, T, I>` semantics;
- a proxy preserves its promised structural surface and does not become the
  nominal target type.

Relevant repository owners are:

```text
docs/spec/next/attributes/
docs/spec/lang/dispatch/interception.md
docs/spec/lang/dispatch/proxies.md
docs/spec/lang/dispatch/callable-reflection.md
```

## 3. Current implementation boundary

The P0 validation on the working tree based on
`next@1c9d39566fe8efc730f01ccca4773a09de3393e9` covered the authoritative
Hypothesis and testkit runtime suites, source fixtures, and Archon lane
selection. The decision tape now carries structural regions and supports
optional and list shrinking. Two compiler/runtime blockers remain for nested
strategy composition. See [implementation evidence](verification.md#5-implementation-evidence-on-next).

The specification audit at `next@81cb1be47021d3bda9ced95a9b4d7fa596e92560`
established these implementation boundaries:

- `packages/testkit` explicitly registers suites/cases and emits
  `##archon-test` records;
- `archon test` builds and executes test targets;
- Archon case filtering is currently applied to reported records after the
  runtime cases have executed;
- the candidate attribute specification describes typed registration but the
  common testing catalog specified here is not yet implemented;
- `packages/hypothesis` already has a concrete typed provider/strategy pipeline,
  replayable `Example` choice tapes, primitive shrinking, and verification
  replay, but does not yet implement the higher-level property authoring model
  specified in the nested subtree.

This document describes the target architecture. It does not silently mark
those implementation deltas as complete.

## 4. Ownership boundary

| Concern | Owner |
|---|---|
| callable declaration/type checking | compiler |
| attribute applicability | compiler + attribute protocols |
| stable test/source identity | compiler/artifact metadata |
| runtime executable entry table | compiler/linker/runtime |
| common assertions and lifecycle | `testkit` |
| property generation/search/shrink | `hypothesis` |
| test events | common testing runtime |
| artifact catalog inspection | Archon |
| pre-run filtering and planning | Archon |
| process/VM isolation | Archon/runtime |
| property counterexample format | Hypothesis |
| property DB location/policy | Archon |
| typed spies/stubs/faults | testing library over interception/proxies |
| testing reflection | ordinary reflection, observational only |

## 5. Documents

| Document | Focus |
|---|---|
| [model.md](model.md) | common semantic ontology and authority boundaries |
| [developer-api.md](developer-api.md) | intended common developer surface |
| [registration.md](registration.md) | typed `@test` and policy contribution registration |
| [catalog-and-planning.md](catalog-and-planning.md) | `TestId`, artifact catalogs, execution handles, plans |
| [assertions.md](assertions.md) | assertion lowering and structured failure identity |
| [events.md](events.md) | structured runtime event protocol |
| [execution.md](execution.md) | lifecycle, resources, deadlines, isolation |
| [reflection.md](reflection.md) | testing metadata visible through reflection |
| [test-doubles.md](test-doubles.md) | typed proxy/interception testing utilities |
| [compile-time-testing.md](compile-time-testing.md) | compile-fail/pass and structured diagnostics |
| [archon.md](archon.md) | selection, scheduling, profiles, replay and reporting |
| [migration.md](migration.md) | staged implementation plan |
| [verification.md](verification.md) | repository audit and generated-package checks |
| [hypothesis/README.md](hypothesis/README.md) | Hypothesis specification index |

## 6. Core invariants

| ID | Rule |
|---|---|
| TEST-ONE-RUNTIME | specialized libraries execute through the common testing runtime |
| TEST-DECLARATION-FIRST | registration operates on canonical existing declarations |
| TEST-STATIC-REGISTRATION | ordinary source tests are registered statically rather than found by runtime scanning |
| TEST-STABLE-ID | every static test has toolchain-owned semantic identity; runtime declaration IDs are compiler-issued |
| TEST-CATALOG-BEFORE-RUN | runtime test metadata can be enumerated without executing test bodies |
| TEST-DESCRIPTOR-NOT-CAPABILITY | public/catalog descriptors do not themselves expose a callable execution capability |
| TEST-FILTER-BEFORE-RUN | filtering changes the plan and excluded runtime tests do not execute |
| TEST-STRUCTURED-EVENTS | runtime-to-tool communication has a structured semantic representation |
| TEST-SOURCE-IDENTITY | structured failures identify their declaration/assertion source |
| TEST-REFLECTION-OBSERVATIONAL | reflected test metadata is descriptive rather than execution/mutation authority |
| TEST-ISOLATION-EXPLICIT | timeout/VM/subprocess containment is explicit execution policy |
| TEST-DISPATCH-REUSE | test doubles reuse typed Telos interception rather than a second mocking dispatch system |

## 7. Non-goals

This specification does not introduce runtime class reopening, string-based
test discovery, arbitrary AST macros, post-publication member injection,
reflection-driven execution, an untyped mocking runtime, or a separate
Hypothesis runner.
