# Testing architecture terminology

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative architecture vocabulary for Telos NEXT**, revised 2026-11-21.

## Structural terms

**Package test scope.** All testable runtime targets and source-test descriptors
owned by one package.

**Effective tests world.** The validated tests development-world namespace and
source path after applying authored manifest configuration or testing defaults.

**Production target.** Ordinary library or binary target.

**Test target.** Compilation/execution boundary capable of owning a runtime test
catalog.

**Unit-test variant.** Testing compilation of a production target that reuses
its canonical module world while enabling registrations, dev dependencies, and
testing metadata.

**Integration-test target.** Independent target rooted in the effective tests
world and consuming the production package as an external dependency.

**Explicit test target.** Author-declared integration target with authored name
and entry.

**Inferred test target.** Integration target derived from a conventional root.
Inference is provenance, not part of logical target identity.

**Test module.** Ordinary module belonging to a testable target. It is not a
target merely because it contains registrations.

## Registration and identity terms

**Static test.** Compiler-known test registration over a canonical declaration.

**Dynamic test.** Runtime-created child below a selected parent; it is absent
from the pre-run static catalog.

**TestTargetIdentity.** Stable package + target-role identity of one runtime test
target.

**Stable TestId.** Toolchain-owned logical identity of one test across ordinary
artifact rebuilds.

**ArtifactIdentity.** Identity of one concrete built artifact generation.

**TestEntryId.** Entry identity valid only within one artifact's private test
execution table.

**TestInstanceIdentity.** Run + stable TestId + ordinal identity of one concrete
execution.

**RuntimeTestDescriptor.** Descriptive catalog record for one static runtime
test. It names an entry but is not executable authority.

**Private TestEntry.** Runtime/linker-owned executable association from one
TestEntryId to a generated adapter and canonical callable target.

## Planning and transport terms

**RuntimeTestCatalog.** Artifact-readable descriptor collection for one test
target and artifact generation.

**WorkspaceTestCatalog.** Logical union of runtime target catalogs and
source-test descriptors selected for one invocation.

**TestPlan.** Frozen pre-execution selection binding stable TestIds to exact
artifact/entry identities, ordinals, and effective policy.

**TestExecutionRequest.** Versioned host-to-runtime request containing selected
entries and run/target execution metadata. It is not the public test catalog.

**Execution capability level.** The artifact/runtime protocol version supported
for test execution, such as legacy harness mode versus direct selected-entry
mode.

**Source test.** Compiler/toolchain-lane test that does not require successful
runtime artifact production.

**Structured test event.** Typed run/test/output/progress/terminal observation
before transport encoding.

**In-flight test.** TestInstance for which TestStarted was observed and no
terminal outcome has yet been recorded.

## Representation separations

The architecture preserves:

~~~text
package                 != test target
module                  != test target
target discovery        != module discovery
module discovery        != test registration
inference provenance    != target identity
stable TestId           != TestEntryId
TestId                  != TestInstanceIdentity
descriptor              != callable authority
catalog                 != execution request
static test             != dynamic child
runtime catalog         != WorkspaceTestCatalog
source lane             != runtime lane
event semantics         != wire encoding
reporter                != test truth
~~~
