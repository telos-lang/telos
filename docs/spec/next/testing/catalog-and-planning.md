# Test identity, catalogs, execution entries, and planning

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

Canonical target/test identity and selection semantics are defined in
[identity-and-selection.md](identity-and-selection.md).

## 1. Stable TestId

Every static test receives an opaque toolchain-owned logical TestId.

For declaration-backed runtime tests its provenance includes enough stable
semantic identity to distinguish package, logical target, module, canonical
declaration/route where relevant, primary test kind, and registration occurrence
where required.

Display names and artifact content digests are not the primary key.

**TEST-STABLE-ID.** Unrelated rebuild changes do not intentionally renumber
logically unchanged tests.

Source/toolchain tests receive equivalent package-relative logical identities
from their source-fixture/index lane.

## 2. Artifact and entry identity

Logical identity and executable identity are different:

~~~text
TestId
    stable logical test identity

ArtifactIdentity
    one concrete built artifact generation

TestEntryId
    executable entry identity valid only within that artifact
~~~

**TEST-ID-ENTRY-SEPARATION.** TestEntryId is not used as persistent test
history/IDE identity, and TestId alone is not sufficient invocation authority.

## 3. Source identity

A source location is package/artifact-relative semantic identity rather than
only an absolute host path.

~~~telos
data SourceLocation(
  source: SourceIdentity,
  span: SourceSpan,
)
~~~

## 4. Runtime test descriptor

Conceptually:

~~~telos
data RuntimeTestDescriptor(
  id: TestId,
  target: TestTargetIdentity,
  module: ModuleIdentity,
  declaration: DeclarationIdentity,
  displayName: String,
  source: SourceLocation,
  kind: TestKindDescriptor,
  tags: List<Symbol>,
  policy: TestPolicyDescriptor,
  execution: TestEntryId,
)
~~~

The structured target/module/declaration fields are authoritative provenance;
display text is derived presentation.

## 5. Private executable entry

The same artifact contains a private table:

~~~text
TestEntryId
    ->
typed/generated execution adapter
    ->
canonical callable target
~~~

Adapters normalize supported source shapes into the common runtime without
exposing a general reflective callable capability.

**TEST-ENTRY-PRIVATE.** A public descriptor may identify an entry but cannot
extract or forge the hidden callable capability represented by that entry.

## 6. Runtime target catalog

Conceptually:

~~~telos
data RuntimeTestCatalog(
  artifact: ArtifactIdentity,
  target: TestTargetIdentity,
  tests: List<RuntimeTestDescriptor>,
)
~~~

The catalog is readable without entering the test program.

A package may therefore contribute several runtime catalogs: library unit,
binary unit, integration, and explicit non-conventional integration targets.

## 7. Source-test descriptors

Compile/source tests do not depend on successful runtime artifacts:

~~~telos
data SourceTestDescriptor(
  id: TestId,
  displayName: String,
  source: SourceLocation,
  kind: CompileTestKind,
  tags: List<Symbol>,
)
~~~

## 8. WorkspaceTestCatalog

Archon forms a logical catalog from all selected package scopes:

~~~text
RuntimeTestCatalog × N
        |
        +----------------+
                         |
SourceTestDescriptor × N |
        |                |
        +-------+--------+
                v
      WorkspaceTestCatalog
~~~

Selection applies across this logical catalog.

## 9. TestPlan

A plan binds logical identity to an exact executable generation:

~~~telos
data PlannedRuntimeTest(
  id: TestId,
  artifact: ArtifactIdentity,
  entry: TestEntryId,
  policy: EffectiveTestPolicy,
  ordinal: Int,
)

data TestPlan(
  run: TestRunIdentity,
  runtime: List<PlannedRuntimeTest>,
  compile: List<PlannedCompileTest>,
)
~~~

The ordinal is zero for the ordinary single execution and distinguishes planned
repeats.

## 10. Stale-plan rejection

Before invocation, runtime/orchestration verifies the artifact identity,
TestId, and TestEntryId relationship. A plan for one artifact generation cannot
silently invoke a different entry after rebuild.

## 11. Selection semantics

Catalog-first selection supports target role/name, text filter, tags, kind,
previous-failure history, changed-dependency selection, shards, and explicit
TestId.

**TEST-FILTER-BEFORE-RUN.** Filtered-out static runtime tests receive no
execution-entry invocation.

Static listing is catalog inspection, not test execution.
