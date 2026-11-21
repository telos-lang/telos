# Test targets and discovery

Status: **candidate normative specification for Telos NEXT**, established 2026-11-21.

This document defines the test topology between packages, build targets, module
graphs, and registered tests. Manifest spelling is owned by the package/toolchain
specification; this document owns testing semantics.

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

Target granularity is therefore not a substitute for per-test isolation.

## 3. Production unit-test variants

A production library target has a synthesized unit-test variant when unit tests
are selected. Binary targets may acquire the same behavior when binary unit
testing is supported.

Conceptually:

~~~text
production library target
    canonical production module graph
    ordinary production dependencies

library unit-test variant
    same logical target/module world
    + testing registrations
    + development dependencies
    + test runtime/artifact metadata
~~~

**TEST-UNIT-VARIANT.** The unit-test variant reuses the production target's
canonical module graph rather than importing the production target as an
unrelated external dependency.

**TEST-UNIT-VISIBILITY.** Unit tests observe declarations according to the
visibility available inside the production target's own semantic/module world.
Testing does not invent a separate visibility bypass.

No authored runner module or explicit test-target manifest entry is required for
the ordinary unit-test variant.

## 4. Integration-test targets

Integration tests are independent development-world targets that consume the
package through its ordinary externally available surface.

**TEST-INTEGRATION-EXTERNAL.** Integration-test targets do not gain private
package access merely because they are tests.

The default integration-test world is conventionally rooted at the package
tests directory. A package/toolchain manifest may explicitly configure the
world or disable convention-based integration-target discovery.

## 5. Integration-root discovery

The ordinary convention recognizes target roots, not every source file
recursively.

At minimum the conventional single-file form is:

~~~text
tests/foo.telos
    -> integration target "foo"
~~~

A directory form may also designate one canonical root unit:

~~~text
tests/http/<canonical root>
    -> integration target "http"

tests/http/client.telos
tests/http/server.telos
    -> modules of the "http" target, not additional targets
~~~

The exact physical spelling of a canonical directory root is owned by the
module/package specification.

**TEST-INTEGRATION-ROOT-DISCOVERY.** Only recognized integration roots create
implicit integration targets. Nested helper modules do not independently become
targets.

**TEST-NO-RECURSIVE-FILE-TARGETS.** Archon must not implement integration
discovery as "every .telos file under tests is a target".

## 6. Module graph authority

Once a target root is known, the ordinary compiler/module machinery determines
its reachable module graph.

**TEST-DISCOVERY-GRAPH-OWNED.** Test orchestration consumes the canonical module
graph. It does not maintain a second filesystem-derived notion of which modules
belong to the target.

A source file outside that graph does not become testable merely because it
contains a test attribute.

## 7. Static tests within targets

After the module graph is formed, compiler registration collects static tests
from declarations in that graph:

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

**TEST-REGISTRATION-NONSTRUCTURAL.** A test registration changes test metadata
for an existing declaration; it cannot create package, target, or module
membership.

## 8. Explicit targets and conventions

Explicit test-target declarations remain supported for non-default layouts,
special entry topology, migration, or specialized isolation.

Conventionally inferred and explicitly declared targets must not silently
shadow each other. A same-identity collision is a manifest/topology error unless
an owning package specification defines an explicit override form.

A package may opt out of automatic integration-target discovery through a
package/toolchain-owned setting analogous to Cargo's autotest control. The exact
manifest spelling is outside this document.

## 9. Source/toolchain tests

Compile/source fixtures are package-owned tests but are not runtime targets.
Their discovery is defined by compile-time-testing.md.

They join runtime descriptors only at the logical WorkspaceTestCatalog layer.

## 10. Required behavior

A conforming implementation satisfies all of the following:

1. adding a static test to an already reachable module requires no target
   manifest edit;
2. adding a conventional integration root requires no explicit target entry;
3. adding a helper module beneath one integration target does not create a new
   target;
4. unit tests can observe the target-internal surface allowed by ordinary module
   semantics;
5. integration tests remain external consumers;
6. an unreachable physical file cannot join a unit target through test
   registration alone;
7. explicit test targets remain available for non-conventional cases.
