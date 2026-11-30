# Test targets and discovery

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

This document defines the test topology between packages, build targets, module
graphs, and registered tests. Manifest integration is specified in
[manifest-integration.md](manifest-integration.md), with owner conflicts tracked
in [cross-spec-reconciliation.md](../../../implementation-spec/architecture-history/testing/candidate-cross-spec-reconciliation.md).

## 1. Package scope

A package is the ownership and selection scope for testing. It may own production
targets, synthesized unit-test variants, integration-test targets, and
source/toolchain tests.

**TEST-PACKAGE-SCOPE.** Selecting a package selects eligible tests owned by that
package; the package itself is not implicitly compiled as one test executable.

## 2. Test target boundary

A runtime test target is a compilation and execution boundary. A target may
contain many modules and many static tests.

**TEST-TARGET-BOUNDARY.** Creating a module or registering a test does not create
a new target.

**TEST-MODULE-NOT-TARGET.** A module containing one or more test registrations
contributes those registrations to its owning target and does not automatically
become an independent executable.

Target granularity is not a substitute for per-test isolation.

## 3. Production unit-test variants

Every test-enabled production library target has a synthesized unit-test
variant. Test-enabled binary targets have corresponding variants.

Conceptually:

~~~text
production target
    canonical production module graph
    ordinary production dependencies

unit-test variant
    same logical target/module world
    + testing registrations
    + development dependencies
    + test runtime/artifact metadata
~~~

**TEST-UNIT-VARIANT.** A unit-test variant reuses the production target's
canonical module graph rather than importing it as an unrelated external
dependency.

**TEST-UNIT-VISIBILITY.** Unit tests observe declarations according to
visibility inside the production target's own semantic/module world. Testing
does not invent a separate visibility bypass.

No authored runner module, [tests] world, or explicit [[test]] entry is required
for a production unit-test variant.

## 4. Integration-test targets

Integration tests are independent development-world targets that consume the
package through its ordinary externally available library surface.

**TEST-INTEGRATION-EXTERNAL.** Integration-test targets do not gain private
package access merely because they are tests.

## 5. Integration-root discovery

The ordinary convention recognizes target roots, not every source file
recursively.

Baseline roots under the effective runtime tests path are:

~~~text
foo.telos
    -> integration target foo

http/.telos
    -> integration target http
~~~

Files below a directory root are modules of that one target graph.

**TEST-INTEGRATION-ROOT-DISCOVERY.** Only recognized roots create inferred
integration targets. Nested helper modules do not independently become targets.

**TEST-NO-RECURSIVE-FILE-TARGETS.** Archon must not implement integration
discovery as "every .telos file recursively under the tests world is a target".

A top-level foo.telos is intentionally a target; helper source that should not
be a target belongs under a grouped target or non-root directory.

## 6. Module graph authority

Once a target root is known, ordinary compiler/module machinery determines its
reachable graph.

**TEST-DISCOVERY-GRAPH-OWNED.** Test orchestration consumes the canonical module
graph and does not maintain a second filesystem-derived notion of membership.

A source file outside that graph does not become testable merely because it
contains a test attribute.

## 7. Static tests within targets

After the graph is formed, compiler registration collects static tests from
canonical declarations in that graph:

~~~text
target root
    |
canonical module graph
    |
canonical declarations
    |
primary test registrations
    |
target RuntimeTestCatalog
~~~

**TEST-REGISTRATION-NONSTRUCTURAL.** Registration changes testing metadata for
an existing declaration; it cannot create package, target, or module membership.

## 8. Explicit targets and conventions

Explicit [[test]] declarations remain supported for non-default layouts,
migration, custom names, or specialized target-level behavior.

Conventionally inferred and explicit targets must not shadow each other. A same
logical Integration(name) identity is a topology error.

Inference provenance is metadata, not target identity.

## 9. Source/toolchain tests

Source/toolchain fixtures are package-owned tests but are not runtime targets.
Their fixed package-relative convention is defined in
[compile-time-testing.md](compile-time-testing.md).

When the runtime integration path is the default tests directory, the
tests/source subtree is excluded from directory target-root inference.

Source descriptors join runtime descriptors only at WorkspaceTestCatalog.

## 10. Required behavior

A conforming implementation satisfies:

1. adding a static test to an already reachable module needs no target manifest
   edit;
2. adding a conventional integration root needs no explicit target entry;
3. helper modules beneath one directory integration target create no new target;
4. unit tests receive ordinary target-internal visibility;
5. integration tests remain external consumers;
6. unreachable production files cannot join unit targets through @test alone;
7. explicit test targets remain available;
8. target names/collisions use normalized identity;
9. source-fixture discovery does not accidentally create runtime targets.
