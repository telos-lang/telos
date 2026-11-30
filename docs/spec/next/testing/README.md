# Testing for Telos NEXT

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

This subtree specifies the common testing semantics for Telos: test topology,
manifest integration, static registration, stable identity, catalogs and plans,
source/toolchain tests, runtime execution, lifecycle/resources, events,
assertions, testing reflection, test doubles, and Archon orchestration.

Current implemented architecture is described separately under
[../../arch/testing/](../../arch/testing/README.md). Property-based testing is
specified under [hypothesis/](hypothesis/README.md). Architecture documents may
explain how compiler, module system, artifact layer, runtime, testkit, and Archon
realize these rules, but may not redefine them.

Several rules intentionally advance beyond the currently older package/artifact
owners. Their required amendments are tracked in
[cross-spec-reconciliation.md](../../../implementation-spec/architecture-history/testing/candidate-cross-spec-reconciliation.md); they are not
silently overridden here.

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
effective test-world + target topology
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
ownership and selection scope for targets, not an implicit executable.
A Hypothesis property is one specialized runtime test kind, not a second runner.

## 2. Discovery layers

Testing uses four distinct forms of discovery:

| Layer | Authority | Result |
|---|---|---|
| package/target discovery | manifest + testing convention | testable targets |
| module discovery | canonical compiler/module graph | modules belonging to a target |
| static test discovery | compiler registration | tests belonging to those modules |
| source-test discovery | package-relative source fixture convention | compiler/toolchain tests |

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
|     \-- synthesized binary unit-test variants
|
+-- integration-test targets
|     \-- each owns an ordinary module graph rooted in the tests world
|
\-- source/toolchain tests
      \-- compile-pass/fail and structured diagnostic fixtures
~~~

Unit variants reuse the production target's semantic/module world. Integration
targets are external development consumers and do not gain private access.

See [targets-and-discovery.md](targets-and-discovery.md),
[manifest-integration.md](manifest-integration.md), and
[identity-and-selection.md](identity-and-selection.md).

## 4. Ownership boundary

| Concern | Owner |
|---|---|
| package/target/module formation | package + module toolchain |
| declaration/type checking | compiler |
| attribute applicability and registration | compiler + attribute protocols |
| stable test/source identity | compiler/toolchain identity metadata |
| runtime test descriptors | compiler/artifact layer |
| private executable entry table | compiler/linker/runtime |
| common assertions, context and lifecycle | testkit/common testing runtime |
| property generation/search/shrink | hypothesis |
| source fixture discovery/matching | Archon/compiler source lane |
| WorkspaceTestCatalog and TestPlan | Archon |
| isolation and supervision | Archon/runtime |
| testing reflection | ordinary reflection, descriptive only |

## 5. Documents

| Document | Focus |
|---|---|
| [model.md](model.md) | common semantic ontology and authority boundaries |
| [targets-and-discovery.md](targets-and-discovery.md) | package/target/module topology and automatic discovery |
| [manifest-integration.md](manifest-integration.md) | effective tests world and Archon.toml testing contract |
| [identity-and-selection.md](identity-and-selection.md) | target identity, TestId, display names and selection algebra |
| [developer-api.md](developer-api.md) | intended developer surface |
| [registration.md](registration.md) | typed test registration and policy contributions |
| [catalog-and-planning.md](catalog-and-planning.md) | catalogs, entry identities and frozen plans |
| [fixtures-and-context.md](fixtures-and-context.md) | TestContext, resources, fixture ordering and cleanup |
| [assertions.md](assertions.md) | assertion lowering and structured failure identity |
| [events.md](events.md) | structured runtime event protocol |
| [execution.md](execution.md) | generated adapters, lifecycle and isolation |
| [reflection.md](reflection.md) | testing metadata visible through reflection |
| [test-doubles.md](test-doubles.md) | typed proxy/interception testing utilities |
| [compile-time-testing.md](compile-time-testing.md) | compile-pass/fail and structured diagnostics |
| [archon.md](archon.md) | selection, scheduling, replay and reporting |
| [cross-spec-reconciliation.md](../../../implementation-spec/architecture-history/testing/candidate-cross-spec-reconciliation.md) | required amendments to external semantic owners |
| [migration.md](../../../implementation-spec/architecture-history/testing/candidate-spec-migration.md) | staged implementation plan |
| [verification.md](../../../implementation-spec/architecture-history/testing/candidate-spec-verification.md) | conformance and implementation-status record |
| [hypothesis/README.md](hypothesis/README.md) | Hypothesis specification index |

## 6. Core invariants

| ID | Rule |
|---|---|
| TEST-ONE-RUNTIME | specialized runtime engines execute through the common testing runtime |
| TEST-PACKAGE-NOT-TARGET | package identity is not executable target identity |
| TEST-MODULE-NOT-TARGET | module identity does not imply a new target |
| TEST-TARGET-GRAPH-AUTHORITY | canonical module graphs determine target membership |
| TEST-DECLARATION-FIRST | registration operates on canonical existing declarations |
| TEST-STATIC-REGISTRATION | ordinary source tests are compiler-registered rather than runtime-scanned |
| TEST-TARGET-IDENTITY | target identity is structured package + role, not an entry string |
| TEST-ID-ENTRY-SEPARATION | stable TestId and artifact-bound TestEntryId are distinct |
| TEST-CATALOG-BEFORE-RUN | static metadata can be enumerated without executing bodies |
| TEST-DESCRIPTOR-NOT-CAPABILITY | catalog/reflection descriptors are not callable authority |
| TEST-PLAN-BEFORE-RUN | static selection is frozen before invocation |
| TEST-FILTER-BEFORE-RUN | excluded static tests receive no entry invocation |
| TEST-FILTER-BEFORE-FIXTURE | excluded static tests acquire no test fixture resources |
| TEST-SEED-SCHEDULE-INDEPENDENT | per-test deterministic seeds do not depend on scheduler order |
| TEST-STRUCTURED-EVENTS | runtime-to-tool communication has structured semantic form |
| TEST-REFLECTION-OBSERVATIONAL | reflected metadata is descriptive, not runner authority |
| TEST-ISOLATION-EXPLICIT | timeout/VM/subprocess containment is explicit policy |
| TEST-DISPATCH-REUSE | test doubles reuse typed Telos interception |

## 7. Non-goals

This specification does not introduce runtime class reopening, recursive
file-as-target discovery, string-based static test discovery, arbitrary AST
macros, post-publication member injection, reflection-driven static execution,
an untyped mocking runtime, or a separate Hypothesis runner.
