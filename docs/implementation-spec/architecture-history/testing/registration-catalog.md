# Test registration and catalog architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative implementation architecture for Telos NEXT**, established 2026-11-21.

## 1. Registration pipeline

After a canonical declaration is formed, attribute analysis may publish a test
registration contribution:

~~~text
canonical declaration
        |
attribute applicability / constant evaluation
        |
RegistrationDerive or equivalent compiler-known bridge
        |
frozen TestRegistration + policy contributions
        |
target catalog builder
        |
RuntimeTestDescriptor + private TestEntry
~~~

Registration never feeds backward into package/target/module formation.

## 2. Ownership

The semantic/compiler layer owns canonical declaration identity, callable shape
validation, attribute applicability, registration conflict detection, and
source provenance.

The testing catalog builder owns normalization of primary registration plus
policy contributions into one descriptor.

The artifact layer owns portable descriptor representation and the relation
between descriptor TestEntryId and the private entry table.

Archon owns selection of descriptors, not registration.

The runtime owns activation of a validated private entry, not static discovery.

## 3. Generated execution adapters

The catalog builder/compiler may generate entry adapters for supported test
shapes. An adapter carries only the authority needed to enter that registered
test under common runtime lifecycle.

Instance-method tests may require receiver construction policy. Module-function
tests can use direct callable adapters. Property/custom kinds may enter an
engine adapter.

Generated adapters remain private and are not projected into ordinary
reflection.

## 4. Reflection boundary

General reflection may expose declaration attributes and descriptive test
registration records.

- **ARCH-TEST-CATALOG-NOT-REFLECTION-SCAN.** Static RuntimeTestCatalog formation
  is compiler/artifact work. The runner must not reconstruct it by scanning
  reflected methods at runtime.

Runtime reflection discovery APIs may remain for dynamic tooling or migration,
but their results are not the static plan authority.

## 5. Policy aggregation

Policy contributions are folded deterministically after primary registration is
known. Singleton conflicts, orphan policies, and invalid test shapes fail before
publication of a partial catalog descriptor.

## 6. Determinism

Catalog ordering and identity assignment must be deterministic from canonical
semantic inputs. Hash-map insertion order, host checkout path, reflection
allocation order, and runtime class-table order cannot affect observable
catalog identity.

## 7. Implemented portable split

The current direct-entry artifact boundary is:

~~~text
TEST_CATALOG_V2 schema V4
    public planning descriptors
    StableTestId + TestEntryId + kind/tags/common policy

TEST_ENTRIES schema V1
    private TestEntryId -> StableCallableRef authority

PORTABLE_EXECUTABLE
    executable code validated against the same admitted semantic generation
~~~

`DIRECT_ENTRIES_V2` is valid only when all three parts are present. Loading
authenticates each private stable callable reference against the admitted
package semantic snapshot before any execution request can resolve it.

V4 primary registration kinds are `Test`, `Example`, `Property`, and
`Bench`. V4 target roles distinguish library unit, binary unit, integration,
manifest example, and manifest benchmark targets. Registration kind and target
role are independent axes.

## 8. Library-owned registration authority

Testing marker/key recognition consumes canonical project/declaration identity,
not merely a matching relative module path and declaration spelling. This
prevents a user package from impersonating testkit/Hypothesis registration keys
by recreating names such as `registration.TestRegistrationKey`.

Hypothesis execution policy is folded/read through the same authenticated
library authority. Standalone testkit `@example` and Hypothesis
`@example(value)` remain distinct primary-registration versus property-policy
concepts.
