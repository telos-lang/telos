# Testing artifact architecture

Status: **authoritative implementation architecture for Telos NEXT**, established 2026-11-21.

## 1. Identity classes

Testing artifacts must preserve three identity classes:

~~~text
Stable TestId
    portable/logical identity for history, IDEs and selection

ArtifactIdentity
    concrete build generation identity

TestEntryId
    artifact-qualified executable entry identity
~~~

A single digest must not serve all three roles.

## 2. Runtime test catalog

Each runtime test target artifact exposes a catalog equivalent to:

~~~text
RuntimeTestCatalog
    artifact identity
    logical target identity
    ordered RuntimeTestDescriptor records
~~~

Each descriptor contains stable TestId, target/module/declaration provenance,
source location, kind, tags, policy descriptor, display projection, and
TestEntryId.

The artifact format may intern these fields and use artifact-local references,
provided their semantic interpretation remains equivalent.

## 3. Private entry table

The executable artifact also contains or reconstructs a private mapping:

~~~text
TestEntryId
    -> generated test adapter
    -> canonical callable/engine authority
~~~

The entry table is not ordinary reflection metadata and need not be serialized
as a public descriptor section.

- **ARCH-TEST-ART-DESCRIPTOR-CAPABILITY-SPLIT.** Reading catalog metadata cannot
  manufacture an arbitrary callable capability.

## 4. Relocation and validation

Artifact loading validates catalog structure and relocates stable/artifact-local
references through owning compiler/runtime identity systems.

A TestEntryId is meaningful only with its owning ArtifactIdentity.

Before direct invocation, the runtime or loader verifies:

~~~text
planned ArtifactIdentity == loaded artifact
planned TestId resolves to descriptor
planned TestEntryId is the descriptor's valid private entry
~~~

Any mismatch fails closed.

## 5. V1 migration

The existing TEST_CATALOG V1 prototype already demonstrates pre-run catalog
inspection, but binds TestId to package digest and carries string target fields.

V2 architecture must split stable identity from artifact generation and replace
string-only execution authority with validated private entry identities.

Compatibility readers may coexist during migration, but V1 IDs must not become
the permanent failure-history or IDE identity.

## 6. Portability

Artifacts never persist raw process-local pointers, reflection allocation
identity, VM object identity, or ambient authority tokens as testing identity.

The artifact owner may define compact indexes, but those indexes are qualified
by the artifact and are not stable TestIds.
