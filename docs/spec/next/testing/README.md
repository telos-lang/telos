# Testing for Telos NEXT

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

This subtree specifies the common testing semantics for Telos: test topology,
static registration, stable identity, catalogs and plans, source/toolchain tests,
runtime execution, events, assertions, testing reflection, test doubles, and
Archon orchestration.

Implementation architecture is specified separately under
../../arch/testing/. Property-based testing is specified under hypothesis/.
Architecture documents may explain how the compiler, module system, artifact
layer, runtime, testkit, and Archon realize these rules, but may not redefine
them.

## 1. Design principle

A test is an ordinary typed Telos declaration that belongs to a testable target
and is statically registered as a test. Registration refers to a canonical
declaration that already exists. It does not create a package, module, target,
selector, route arm, field, component, associated type, or nominal conformance.

The normative pipeline is:

~~~text
workspace/package selection
        |
        v
test-target topology
        |
        v
canonical target module graph
        |
        v
canonical declaration
        |
        v
static test registration
        |
        v
target runtime catalog
        |
        +------------------- source/toolchain descriptors
        |                              |
        +---------------+--------------+
                        v
              WorkspaceTestCatalog
                        |
                        v
                    TestPlan
                        |
                        v
              execution + supervision
                        |
                        v
              structured events/outcomes
~~~

A module containing tests is not thereby a test target. A package is the
ownership and selection scope for test targets, not an implicit executable.
A Hypothesis property is one specialized runtime test kind, not a second runner.

## 2. Discovery layers

Testing uses four distinct forms of discovery:

| Layer | Authority | Result |
|---|---|---|
| package/target discovery | manifest plus testing conventions | testable targets |
| module discovery | canonical compiler/module graph | modules belonging to a target |
| static test discovery | compiler registration | tests belonging to those modules |
| source-test discovery | source fixture/index convention | compiler/toolchain tests |

**TEST-DISCOVERY-SEPARATION.** These layers remain distinct. Archon does not
recursively scan production source files to invent module membership, and a
test attribute does not make an otherwise unreachable file part of a target.

## 3. Topology summary

A package may own:

~~~text
Package
|
+-- library target
|     \-- synthesized library unit-test variant
|
+-- binary targets
|     \-- synthesized binary unit-test variants when supported
|
+-- integration-test targets
|     \-- each owns an ordinary module graph rooted in the test world
|
\-- source/toolchain tests
      \-- compile-pass/fail and structured diagnostic fixtures
~~~

Unit-test variants reuse the semantic/module world of the production target so
they can test the target's internal surface according to ordinary target
visibility. Integration-test targets are external development-world consumers
of the package and do not gain private access.

See targets-and-discovery.md.

## 4. Ownership boundary

| Concern | Owner |
|---|---|
| package/target/module formation | package + module toolchain |
| declaration/type checking | compiler |
| attribute applicability and registration | compiler + attribute protocols |
| stable test/source identity | compiler/toolchain metadata |
| runtime test descriptors | compiler/artifact layer |
| private executable entry table | compiler/linker/runtime |
| common assertions and lifecycle | testkit/common testing runtime |
| property generation/search/shrink | hypothesis |
| source fixture discovery/matching | Archon/compiler source lane |
| workspace catalog and TestPlan | Archon |
| isolation and supervision | Archon/runtime |
| testing reflection | ordinary reflection, descriptive only |

## 5. Documents

| Document | Focus |
|---|---|
| model.md | common semantic ontology and authority boundaries |
| targets-and-discovery.md | package/target/module topology and automatic discovery |
| developer-api.md | intended developer surface |
| registration.md | typed test registration and policy contributions |
| catalog-and-planning.md | stable identities, artifact catalogs, entry identities, plans |
| assertions.md | assertion lowering and structured failure identity |
| events.md | structured runtime event protocol |
| execution.md | lifecycle, generated adapters, resources and isolation |
| reflection.md | testing metadata visible through reflection |
| test-doubles.md | typed proxy/interception testing utilities |
| compile-time-testing.md | compile-pass/fail and structured diagnostics |
| archon.md | selection, scheduling, profiles, replay and reporting |
| migration.md | staged implementation plan |
| verification.md | conformance and implementation-status record |
| hypothesis/README.md | Hypothesis specification index |

## 6. Core invariants

| ID | Rule |
|---|---|
| TEST-ONE-RUNTIME | specialized runtime engines execute through the common testing runtime |
| TEST-PACKAGE-NOT-TARGET | package identity is not executable test-target identity |
| TEST-MODULE-NOT-TARGET | module identity does not imply a new test target |
| TEST-TARGET-GRAPH-AUTHORITY | canonical module graphs, not recursive source scanning, determine target membership |
| TEST-DECLARATION-FIRST | registration operates on canonical existing declarations |
| TEST-STATIC-REGISTRATION | ordinary source tests are compiler-registered rather than runtime-scanned |
| TEST-CATALOG-BEFORE-RUN | static runtime metadata can be enumerated without executing test bodies |
| TEST-DESCRIPTOR-NOT-CAPABILITY | catalog/reflection descriptors are not callable execution authority |
| TEST-ID-ENTRY-SEPARATION | stable logical TestId and artifact-bound TestEntryId are distinct |
| TEST-PLAN-BEFORE-RUN | static selection is frozen before invocation |
| TEST-FILTER-BEFORE-RUN | excluded static tests receive no execution-entry invocation |
| TEST-STRUCTURED-EVENTS | runtime-to-tool communication has a structured semantic representation |
| TEST-REFLECTION-OBSERVATIONAL | reflected metadata is descriptive, not runner authority |
| TEST-ISOLATION-EXPLICIT | timeout/VM/subprocess containment is explicit execution policy |
| TEST-DISPATCH-REUSE | test doubles reuse typed Telos interception rather than a second dispatch system |

## 7. Non-goals

This specification does not introduce runtime class reopening, recursive
file-as-target discovery, string-based static test discovery, arbitrary AST
macros, post-publication member injection, reflection-driven static execution,
an untyped mocking runtime, or a separate Hypothesis runner.
