# Testing compatibility and migration architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative migration architecture for Telos NEXT**, established 2026-11-21.

## 1. Principle

Compatibility paths preserve old packages while the new static architecture
lands, but they must not become alternate semantic authorities.

The runner chooses one execution capability for each artifact/target and makes
that choice explicit.

## 2. Capability levels

A useful migration model is:

| Capability | Discovery/planning | Execution |
|---|---|---|
| LegacyHarnessV1 | target exists only from explicit manifest; Suite cases runtime-known | authored entry calls Harness.run |
| CatalogPlanningV1 | TEST_CATALOG V1 plans compiler-known @test subset | name-based deselection + legacy harness |
| DirectEntriesV2 | complete static target catalog before run | selected TestEntryId adapters |

Source fixtures remain their own lane throughout.

## 3. No duplicate static execution

A DirectEntriesV2 target must not also reflection-scan the same @test
registrations through TestCatalog.discover and execute them again.

- **ARCH-TEST-MIGRATION-NO-DUPLICATES.** One static registration has one
  canonical execution path per target invocation.

A target may still deliberately create dynamic Suite children after a selected
static parent starts.

## 4. Legacy-only cases

Hand-registered Suite cases that have no static registration are legacy/dynamic
cases. Until migrated:

- they cannot receive stable compiler-issued static TestEntryId values;
- --id cannot select them as static entries;
- list may require legacy runtime listing and must label the source as dynamic/
  legacy rather than pretending it came from the artifact catalog;
- name filters remain guest-side compatibility behavior.

Packages should migrate stable ordinary cases to @test/@property and retain
programmatic suites only where runtime generation is intentional.

## 5. Listing behavior during transition

The CLI may distinguish:

~~~text
static catalog entries
legacy runtime-discovered cases
dynamic children unavailable pre-run
~~~

The normative body-free --list guarantee applies to static entries and source
fixtures. A compatibility command that executes a legacy target solely to ask
its Harness for names must be labeled legacy and must not be conflated with
static catalog listing.

## 6. Manifest migration

Convention-based integration discovery is introduced without deleting explicit
[[test]].

A package may first keep explicit roots, then remove declarations that exactly
match inferred roots after collision diagnostics and target identity are stable.

The default [tests] world must be available before removing [tests] boilerplate.

## 7. Identity migration

TEST_CATALOG V1's package-digest ID remains an artifact freshness token during
transition but must not be persisted as the final stable TestId.

History/replay databases should not be migrated onto the V1 ID as a permanent
schema.

## 8. Protocol migration

ARCHON_TEST_FILTER/DESELECT/EXCLUDE remain compatibility transport only.

DirectEntriesV2 uses the versioned selected-entry request. Capability metadata,
not stdout heuristics, selects the path.

## 9. Removal gates

A compatibility bridge is removable only after:

1. all repository packages using it are identified;
2. equivalent selection/listing/outcome behavior exists in the replacement;
3. timeout/crash supervision parity is demonstrated;
4. machine reporters have parity;
5. mixed-version compatibility tests pass;
6. no standard package depends on the bridge unintentionally.

## 10. Diagnostics

When a user requests a feature unavailable to a legacy target, diagnostics
should state the capability boundary. For example, an exact stable TestId
selector should not silently degrade to substring matching.
