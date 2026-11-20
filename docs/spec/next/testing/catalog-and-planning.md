# Test identity, catalogs, execution entries, and planning

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

## 1. `TestId`

Every static test receives an opaque toolchain-owned semantic identity. Runtime declaration tests receive compiler-issued IDs; source/toolchain fixtures receive IDs from the compiler/Archon fixture-index lane.

The identity includes enough canonical provenance to distinguish:

```text
package
module
canonical declaration
overload/route identity where relevant
primary test-kind registration
```

Display names are not the primary key.

The compiler's declaration-identity stability rules govern whether rename/move
operations preserve or change `TestId`.

## 2. `SourceIdentity`

A test/source location is artifact/package-relative semantic identity, not only
an absolute host path.

Conceptually:

```telos
data SourceLocation(
  source: SourceIdentity,
  span: SourceSpan,
)
```

## 3. Public runtime-test descriptor

A runtime artifact exposes observational metadata such as:

```telos
data RuntimeTestDescriptor(
  id: TestId,
  displayName: String,
  source: SourceLocation,
  kind: TestKindDescriptor,
  tags: List<Symbol>,
  policy: TestPolicyDescriptor,
  execution: TestEntryId,
)
```

`TestEntryId` is an opaque artifact-local reference. It is not a callable.

## 4. Private executable entry

The same artifact contains a private compiler/runtime table:

```text
TestEntryId
    ->
typed/generated execution adapter
    ->
canonical callable target
```

The entry table may contain generated thunks/adapters needed to invoke a test
under the common runtime.

It is not part of general reflection.

**TEST-ENTRY-PRIVATE.** A public descriptor may identify an executable entry
but cannot extract or forge the hidden callable capability represented by that
entry.

## 5. Runtime artifact catalog

Conceptually:

```telos
data RuntimeTestCatalog(
  artifact: ArtifactIdentity,
  tests: List<RuntimeTestDescriptor>,
)
```

This is a runtime collection. It is deliberately `List<...>`, not a static
`PositionalPack<...>`.

The catalog can be loaded without entering the test program.

*Prototype status:* the catalog is the `TEST_CATALOG` artifact section and the
entry table is its target fields; see `migration.md` §4 for what is and is not
carried.

## 6. Compile/source test descriptors

Compile-fail tests cannot depend on a successfully built runtime artifact.
Archon therefore also understands source/toolchain descriptors discovered from
the project/fixture index:

```telos
data SourceTestDescriptor(
  id: TestId,
  displayName: String,
  source: SourceLocation,
  kind: CompileTestKind,
  tags: List<Symbol>,
)
```

The exact storage may be manifest metadata or a compiler-test fixture index.

## 7. Workspace catalog

Archon forms a logical catalog:

```text
WorkspaceTestCatalog
    runtime artifact descriptors
    + source/toolchain descriptors
```

Selection is applied across this logical catalog.

## 8. `TestPlan`

A plan references exact catalog generations:

```telos
data PlannedRuntimeTest(
  id: TestId,
  artifact: ArtifactIdentity,
  entry: TestEntryId,
  policy: EffectiveTestPolicy,
)

data TestPlan(
  run: TestRunIdentity,
  runtime: List<PlannedRuntimeTest>,
  compile: List<PlannedCompileTest>,
)
```

These are conceptual data shapes; the actual Archon implementation may use Rust
types instead of Telos values.

## 9. Stale-plan rejection

A plan created for one artifact generation cannot silently execute another
entry after a rebuild.

The runtime verifies:

```text
artifact identity
TestId
TestEntryId
```

against the loaded artifact before invocation.

## 10. Selection semantics

Catalog-first selection enables:

```text
name/filter
tag/include/exclude
kind
previous failure
changed dependency
shard
explicit TestId
```

Filtered-out runtime tests never receive an execution entry invocation.
