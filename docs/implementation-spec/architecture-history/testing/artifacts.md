# Testing artifact architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative implementation architecture for Telos NEXT**, revised 2026-11-21.

## 1. Identity classes

Testing artifacts preserve:

~~~text
Stable TestId
    portable/logical identity for history, IDEs and selection

ArtifactIdentity
    concrete build generation identity

TestEntryId
    artifact-qualified executable entry identity

TestInstanceIdentity
    run + stable TestId + ordinal, not artifact identity
~~~

A single digest must not serve all roles.

## 2. Stable TestId inputs

The final stable ID uses domain-separated canonical stable identity inputs:

~~~text
stable package identity
stable TestTargetIdentity
stable module identity
stable declaration/callable identity
primary test-kind identity
registration occurrence when required
~~~

Whole-package content digest, checkout path, artifact path, process-local
ResolvedProjectId/ModuleId allocation, and display text are excluded.

Artifact format owners must specify a versioned canonical byte encoding for
these inputs.

## 3. Runtime test catalog

Each runtime target artifact exposes a catalog equivalent to:

~~~text
RuntimeTestCatalog
    ArtifactIdentity
    logical TestTargetIdentity
    ordered RuntimeTestDescriptor records
~~~

Each descriptor contains stable TestId, target/module/declaration provenance,
source location, kind, tags, policy, display projection, and TestEntryId.

The artifact may intern fields and use artifact-local references when semantic
interpretation remains equivalent.

## 4. Private entry table

The executable artifact contains or reconstructs:

~~~text
TestEntryId
    -> generated test adapter
    -> canonical callable/engine authority
~~~

The entry table is not ordinary reflection metadata.

- **ARCH-TEST-ART-DESCRIPTOR-CAPABILITY-SPLIT.** Reading catalog metadata cannot
  manufacture arbitrary callable capability.

## 5. Relocation and validation

A TestEntryId is meaningful only with its ArtifactIdentity.

Before invocation:

~~~text
planned ArtifactIdentity == loaded artifact
planned stable TestId resolves to descriptor
planned TestEntryId == descriptor's valid private entry
~~~

Any mismatch fails closed.

## 6. V1 migration

Existing TEST_CATALOG V1 derives its 128-bit TestId from package_digest +
module/owner/selector/occurrence and numbers entries densely.

That is appropriate as artifact-bound stale-plan evidence but not persistent
logical identity.

V2 must separate stable TestId from artifact generation and add target/source/
kind/policy provenance plus direct entry adapters.

Compatibility readers may coexist, but V1 IDs must not become the permanent
history/replay/IDE schema.

## 7. Capability declaration

The artifact/runtime launch contract declares its testing execution capability,
for example CatalogPlanningV1 or DirectEntriesV2.

Capability metadata determines whether Archon may send direct selected-entry
requests. Stdout behavior is not capability negotiation.

## 8. Portability

Artifacts never persist raw process-local pointers, reflection allocation
identity, VM object identity, local world IDs, or ambient authority tokens as
testing identity.

Compact indexes are qualified by artifact and are not stable TestIds.
