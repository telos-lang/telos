# Testing identity and selection architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative implementation architecture for Telos NEXT**, established 2026-11-21.

## 1. Target identity

The implementation needs a stable logical target key equivalent to:

~~~text
StableTestTargetKey {
    package: StablePackageRef,
    role:
        LibraryUnit
      | BinaryUnit(normalized binary name)
      | Integration(normalized target name)
      | Example(normalized manifest-example target name)
      | Bench(normalized manifest-benchmark target name)
}
~~~

Inferred-versus-explicit origin is retained as descriptor provenance but is
excluded from the key.

Archon's current TargetId(package, kind, name) is a useful local model, but
persistent testing identity must use stable package identity rather than only a
process/session-local package string.

## 2. Stable TestId derivation

The final TestId derivation is domain-separated over canonical stable inputs:

~~~text
test-id-domain
stable package identity
stable test-target key
stable module identity
stable declaration/callable identity
primary test-kind identity
registration occurrence if semantically required
~~~

A package content digest is deliberately excluded.

- **ARCH-TEST-ID-NO-PACKAGE-DIGEST.** Package/artifact content digests are
  freshness evidence, not logical test identity.

The exact byte encoding belongs to artifact/identity specifications and must be
canonical and versioned.

## 3. Artifact-bound identity

ArtifactIdentity identifies the built generation. TestEntryId is a dense or
otherwise compact index qualified by that artifact.

A plan therefore binds:

~~~text
stable TestId
    +
ArtifactIdentity
    +
TestEntryId
~~~

instead of forcing one identifier to serve persistence and stale-plan safety.

## 4. Instance identity

Execution emits TestInstanceIdentity(run, stable TestId, ordinal).

Ordinal is assigned by the plan/scheduler before execution and is not derived
from completion order. A restart of the same planned instance preserves its
ordinal; a user-requested repeat receives another ordinal.

## 5. Display-name projection

One shared projection function derives the textual form defined by the
normative identity-and-selection specification.

Archon, testkit compatibility adapters, IDE adapters, and reporters should call
that projection rather than hand-formatting independent target::suite::case
strings.

Legacy suite/case names are compatibility aliases only.

## 6. Filter engine

The selection engine operates on structured WorkspaceTestCatalog descriptors.

Compatibility substring filtering is implemented by projecting each descriptor
once and applying a literal case-sensitive contains operation.

Target-role, kind, tag, history, changed-test, and explicit-ID selection use
structured fields/sets directly. They do not parse the display string.

## 7. Selection algebra

Planning proceeds:

~~~text
workspace/package candidates
    ∩ lane
    ∩ target selector
    ∩ explicit TestId set when supplied
    ∩ kind
    ∩ include tags
    - exclude tags
    ∩ history/changed/shard selectors
    ∩ text filter
~~~

Equivalent set operations may be reordered for efficiency when they produce the
same result and diagnostics.

Unknown explicit TestId is diagnosed before launch.

## 8. History

History storage uses stable TestId as the primary test key and records schema,
toolchain, timestamps, duration/outcome, optional artifact provenance, and
flakiness data.

History lookup never returns executable authority. Current catalog resolution
must still produce a valid artifact + TestEntryId.

## 9. Current TestId migration state

Runtime `TEST_CATALOG_V2` entries and package-relative source fixtures now use
the same opaque 128-bit `StableTestId` type with domain-separated derivations.
Runtime IDs derive from logical package identity + structured target role +
canonical callable provenance + registration kind; source IDs derive from
logical package identity + canonical fixture-relative path. Artifact/content
digests do not serve as persistent test identity.

The Telos testkit structural `TestId(lane, namespace, path)` and
`TEST_CATALOG` V1 remain compatibility surfaces. They must not replace the
opaque StableTestId in history, direct execution authority, or new IDE/replay
surfaces.

## 10. Current history implementation

Archon's persisted state is schema-versioned. Failure history is keyed by
opaque StableTestId. Runtime `--changed` target-success history uses a
structured package/version/target-role key plus the exact current artifact
identity. Migration from the previous unversioned state preserves only safe
failed StableTestIds and discards ambiguous presentation-keyed target cache
entries.

Timing/flakiness/timestamp history and semantic dependency-based changed-test
evidence remain future extensions.
