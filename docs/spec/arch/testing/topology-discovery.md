# Testing topology and discovery architecture

Status: **authoritative implementation architecture for Telos NEXT**, established 2026-11-21.

## 1. Effective topology product

Before building runtime test artifacts, the toolchain derives an effective
package test topology equivalent to:

~~~text
PackageTestTopology
    unit variants
    inferred integration targets
    explicit integration/test targets
    source-test roots
~~~

The physical Rust representation is implementation-defined.

Archon consumes this effective product rather than treating the raw manifest's
explicit test list as the whole test universe.

## 2. Three runtime discovery stages

Runtime testing deliberately uses three different authorities:

~~~text
filesystem/manifest convention
    -> discover target roots

compiler/module system
    -> form module graph for each target

compiler registration
    -> collect static tests from canonical declarations
~~~

- **ARCH-TEST-TOPOLOGY-THREE-STAGE.** No stage substitutes for another.
  Recursive file scanning cannot replace module formation, and @test cannot
  create target membership.

## 3. Unit-test variants

For a production library target, unit-test derivation starts with the exact
canonical production target/module graph and changes build purpose, not module
identity.

Conceptually the derived build adds:

~~~text
test build purpose
development dependencies
test-registration projection
test runtime linkage
test catalog / private entry emission
~~~

while retaining the production target's internal module world and visibility.

Binary variants follow the same architecture once supported.

## 4. Integration discovery

Integration discovery scans only the configured integration-test world for
recognized target-root forms.

The implementation may enumerate directory entries to find roots, but after a
root is recognized it hands module formation to the ordinary module system.

A helper source file is not a target unless it independently satisfies a
defined root convention.

## 5. Explicit targets

Explicit test targets are merged with inferred integration targets into one
effective target set.

Same logical target identity from explicit and inferred sources is rejected
unless a future manifest owner defines an explicit override form. The testing
architecture does not infer override intent from declaration order.

## 6. Source-test roots

Source-test roots are recorded in the package test topology but are not
converted into runtime build targets. Their descriptors are produced through
the source lane and later merged with runtime catalogs.

## 7. Caching

Effective topology may be cached when keyed by every manifest, directory, and
module-resolution input that can affect it. Cache state is non-semantic:
recomputation from authoritative inputs must produce the same topology.

## 8. Required implementation interfaces

Conforming architecture needs equivalents of:

~~~text
derive_package_test_topology(package, manifest, filesystem)
derive_unit_test_variant(production_target)
discover_integration_roots(test_world)
merge_explicit_and_inferred_targets(...)
build_canonical_module_graph(target_root)
collect_static_test_registrations(module_graph)
~~~

These interfaces may be distributed across crates but cannot duplicate module
resolution rules.
