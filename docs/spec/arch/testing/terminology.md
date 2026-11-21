# Testing architecture terminology

Status: **authoritative architecture vocabulary for Telos NEXT**, established 2026-11-21.

## Structural terms

**Package test scope.** All testable runtime targets and source-test descriptors
owned by one package.

**Production target.** Ordinary library or binary target compiled for normal
program use.

**Test target.** Compilation/execution boundary capable of owning a runtime test
catalog.

**Unit-test variant.** Testing compilation of a production target that reuses
its canonical module world while enabling testing registrations, development
dependencies, and testing metadata.

**Integration-test target.** Independent development-world target rooted under
the package's test world and consuming the package as an external dependency.

**Explicit test target.** Author-declared non-conventional test target retained
for custom topology or migration.

**Test module.** Ordinary module belonging to a testable target. A test module
is not a target merely because it contains registrations.

## Registration and identity terms

**Static test.** Compiler-known test registration over a canonical declaration.

**Dynamic test.** Runtime-created child test below a selected static or dynamic
parent; it is not part of the pre-run static catalog.

**Stable TestId.** Toolchain-owned logical identity of one test across ordinary
artifact rebuilds.

**ArtifactIdentity.** Identity of one concrete built artifact generation.

**TestEntryId.** Entry identity valid only within one artifact's private test
execution table.

**RuntimeTestDescriptor.** Descriptive catalog record for one static runtime
test. It names an entry but is not itself executable authority.

**Private TestEntry.** Runtime/linker-owned executable association from one
TestEntryId to a generated adapter and canonical callable target.

## Planning and execution terms

**RuntimeTestCatalog.** Artifact-readable descriptor collection for one test
target and artifact generation.

**WorkspaceTestCatalog.** Logical union of runtime target catalogs and
source-test descriptors selected for a workspace/package invocation.

**TestPlan.** Frozen pre-execution selection binding stable TestIds to exact
artifact/entry identities and effective policy.

**Source test.** Compiler/toolchain-lane test such as compile-pass/fail or
structured diagnostic fixture that does not require successful runtime artifact
production.

**Execution lane.** Mechanism that executes planned tests. Runtime and source
lanes may differ physically while sharing identity, planning, and reporting.

**Structured test event.** Typed run/test/output/progress/terminal observation
before transport encoding.

**In-flight test.** Test instance for which TestStarted was observed and no
terminal outcome has yet been recorded.

## Representation separations

The architecture preserves:

~~~text
package                 != test target
module                  != test target
target discovery        != module discovery
module discovery        != test registration
stable TestId           != TestEntryId
descriptor              != callable authority
static test             != dynamic child
runtime catalog         != WorkspaceTestCatalog
source lane             != runtime lane
event semantics         != wire encoding
reporter                != test truth
~~~
