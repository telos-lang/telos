# Manifest and module-system testing integration

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative implementation architecture for Telos NEXT**, revised 2026-11-21.

This document maps the testing-side manifest contract onto telos-modules without
making Archon a second manifest or module resolver.

## 1. Current baseline

Today Manifest stores:

~~~text
production world
[tests] DevelopmentWorld when authored
Manifest.tests = explicit [[test]] targets
~~~

Manifest::world_view(World::Development(Tests)) returns None when [tests] is
absent, and validation requires a [tests] world whenever explicit [[test]]
targets exist.

The older package-model specification also declares explicit integration tests
only. The NEXT testing architecture therefore requires an owner-level amendment,
not merely an Archon behavior change.

## 2. Authored versus effective configuration

Preserve:

~~~text
authored manifest facts
    explicit [tests]
    explicit [[test]]
    automatic-discovery opt-out

effective testing topology
    effective tests world
    inferred integration targets
    explicit integration targets
    production unit-test variants
~~~

Manifest.tests should continue to mean authored explicit targets unless
deliberately renamed. Derived targets must not be written back as authored data.

## 3. Effective tests-world projection

Package/module infrastructure provides one operation equivalent to:

~~~text
effective_tests_world(manifest)
    -> validated namespace/path/provenance
~~~

If [tests] exists, validate/use it. Otherwise derive:

~~~text
namespace = <package namespace>_tests
path = tests
provenance = Default
~~~

Derived values run through the same collision, reserved-name, relative-path,
overlap, and development-world validation as authored values.

- **ARCH-TEST-MANIFEST-DEFAULT-VALIDATED.** A default tests world is never
  exempt from normal manifest/world validation.

Compiler, LSP, Archon, project discovery, and source resolver consume this one
effective projection.

## 4. Target-root discovery owner

Filesystem convention is package/module infrastructure work, not an Archon-only
scan.

A resolver equivalent to:

~~~text
resolve_test_topology(package_root, manifest, source_provider)
    -> PackageTestTopology
~~~

should live in or immediately above telos-modules so all tools observe the same
roots and normalized identities.

Archon requests the result; it does not reimplement physical-name normalization
or package-root rules.

## 5. Runtime root forms

Baseline inferred runtime integration roots under the effective tests path are:

~~~text
<name>.telos
<name>/.telos
~~~

The physical name is normalized through the same ModuleComponent/package
normalizer used elsewhere. Normalization collision is diagnosed by common
topology infrastructure.

If the effective runtime path is default tests, child directory source is
reserved from directory target inference because package-relative tests/source
belongs to the separate source-test lane.

## 6. Source-test convention is independent

Source fixtures remain:

~~~text
<package root>/tests/source/**/fixture.toml
~~~

regardless of [tests].path.

The source lane does not need an effective runtime tests world merely to
discover fixtures.

## 7. Module graph construction

After a target root is identified, ordinary source-provider/module resolution
creates its canonical graph.

Testing does not define a second directory-module algorithm. Directory .telos
semantics come from the existing source-provider/package-root model.

## 8. Integration dependency view

An integration development view contains:

~~~text
normal dependencies
+ development dependencies
+ package library itself when [lib] exists
~~~

This matches current development-world dependency direction and preserves
integration-as-external-consumer semantics.

## 9. Unit-test derivation

Unit variants do not use the tests development world.

A unit variant takes a production target graph and augments build purpose with
development dependencies, registration/catalog emission, testing runtime
linkage, and execution adapters.

Production module identity and visibility remain authoritative.

## 10. Automatic discovery opt-out

The topology resolver consumes the manifest's automatic-integration discovery
boolean.

Disabled means omit inferred roots while retaining explicit [[test]], unit
variants, and source fixtures.

## 11. Incremental/LSP consequences

Topology fingerprint includes manifest test-world configuration, autotest
policy, discovered root names/types, and relevant source-provider directory
facts, but not arbitrary test body bytes.

Adding/removing/renaming roots invalidates topology. Editing a body inside an
existing module invalidates ordinary semantic products without necessarily
changing target topology.

LSP ownership/navigation must agree with Archon target/module classification.
