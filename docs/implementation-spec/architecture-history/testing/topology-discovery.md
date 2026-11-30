# Testing topology and discovery architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative implementation architecture for Telos NEXT**, revised 2026-11-21.

## 1. Effective topology product

Before building runtime test artifacts, package/module infrastructure derives an
effective topology equivalent to:

~~~text
PackageTestTopology {
    effective_tests_world
    unit_variants
    integration_targets [
        identity
        root/entry
        provenance: Inferred | Explicit
    ]
    source_test_root = <package>/tests/source
}
~~~

Archon consumes this product rather than treating raw Manifest.tests as the
whole test universe.

## 2. Three runtime discovery stages

~~~text
filesystem/manifest convention
    -> discover runtime target roots

compiler/module system
    -> form module graph for each target

compiler registration
    -> collect static tests from canonical declarations
~~~

- **ARCH-TEST-TOPOLOGY-THREE-STAGE.** No stage substitutes for another.
  Recursive file scanning cannot replace module formation, and @test cannot
  create target membership.

## 3. Unit-test variants

For each test-enabled production target, unit derivation starts with the exact
production target/module graph and changes build purpose, not module identity.

The derived build adds dev dependencies, registration projection, testing
runtime linkage, and catalog/private entry emission while retaining production
visibility.

## 4. Effective integration world

The resolver obtains the effective runtime tests world from common manifest/
module infrastructure. It does not locally construct <package>_tests or assume
tests/ without validation.

See [manifest-module-integration.md](manifest-module-integration.md).

## 5. Integration discovery

The resolver scans only the effective runtime tests-world root for:

~~~text
<name>.telos
<name>/.telos
~~~

After one root is recognized, module formation is delegated to the ordinary
module system.

When the effective path is default tests, child directory source is reserved
for the separate source-test lane and excluded from directory root inference.

## 6. Explicit targets

Explicit targets normalize to the same Integration(name) identity as inferred
targets.

A same-identity inferred/explicit pair is rejected. Declaration order never
implies override.

## 7. Helpers

A top-level source file satisfying the file-root convention is an integration
target. Shared helpers therefore live under a grouped target or non-root
directory.

No magic support/common/helper filename exceptions exist.

## 8. Source-test root

The source-test root is always package-relative tests/source for the current
source-testing specification and is not relocated by [tests].path.

It is recorded in PackageTestTopology for unified planning but is not converted
into a runtime build target.

## 9. Caching

Effective topology may be cached when keyed by every manifest, directory, and
source-provider fact affecting roots/identity. Body contents that cannot affect
topology should not invalidate root discovery alone.

Cache state is non-semantic.

## 10. Required implementation interfaces

Conforming architecture needs equivalents of:

~~~text
effective_tests_world(manifest)
resolve_package_test_topology(package_root, manifest, source_provider)
derive_unit_test_variant(production_target)
discover_integration_roots(effective_tests_world)
merge_explicit_and_inferred_targets(...)
build_canonical_module_graph(target_root)
collect_static_test_registrations(module_graph)
discover_source_test_descriptors(package_root/tests/source)
~~~

These operations may be distributed across crates but cannot duplicate module
resolution or physical-name normalization rules.
