# Test registration and catalog architecture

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
