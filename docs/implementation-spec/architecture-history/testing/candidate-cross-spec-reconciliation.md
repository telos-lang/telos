# Cross-specification reconciliation requirements

> Historical candidate-spec planning or audit evidence; not current implementation architecture.

Status: **candidate ratification checklist for Telos NEXT testing**, established 2026-11-21.

The testing design in this subtree intentionally advances beyond several
currently accepted/older package and artifact assumptions. Those owning
specifications must be amended before the affected implementation slices are
considered ratified.

This document records the conflicts; it does not silently seize ownership from
those specifications.

## 1. Package-model conflict

The current package-model specification states, for its initial testing model:

~~~text
tests are integration tests only
explicit [[test]] targets only
no @test discovery
no unit-test declarations in production modules
[tests] namespace required when [[test]] exists
~~~

The NEXT testing design changes all five points:

~~~text
production targets have unit-test variants
static @test/@property registration is compiler-known
integration target roots may be inferred by convention
[tests] has an effective default for ordinary testing
explicit [[test]] remains supported but is no longer exhaustive
~~~

Therefore the package-model owner must be amended before T10-T13 of
[migration.md](candidate-spec-migration.md) are ratified complete.

## 2. Required package-model amendment

The package specification must adopt at least:

1. test targets remain package-owned products, not independent packages;
2. a production target may have a test build-purpose variant without changing
   package/module identity;
3. unit-test variants use production same-target visibility plus development
   dependencies;
4. integration targets remain external development consumers;
5. [tests] may be omitted when the effective default tests world is valid;
6. explicit [[test]] targets use the effective tests world;
7. automatic integration-root discovery is a toolchain convention normalized
   into the same TargetId(package, test, name) model;
8. automatic discovery has a narrow opt-out;
9. inferred and explicit same-identity targets conflict deterministically;
10. source/toolchain fixtures remain separate from runtime target enumeration.

The package spec should retain its important existing principle that physical
placement is not itself canonical package/module identity. The new discovery
rule only identifies target roots; the module system still owns canonical
module identity.

## 3. Module-system requirements

The module/project owner must expose one effective tests-world projection to
Archon, compiler, and LSP.

It must also define how a conventional file/directory target root becomes a
canonical entry/module graph without allowing Archon to invent another module
resolver.

The current development-world dependency rule remains useful:

~~~text
normal dependencies
+ dev dependencies
+ package library as an external dependency for integration targets
~~~

Unit variants are a separate production-world test build purpose and must not
be implemented by pretending they are integration overlays.

## 4. Attribute-system requirements

Static testing depends on the attribute system being able to register canonical
callable declarations without runtime scanning.

The attribute owner must support the declaration shapes the testing spec admits,
including module functions when module-function attribute applicability is
ratified.

Testing policy attributes are registration contributions. They do not gain
structural mutation authority.

If ATTR001 stages support incrementally, test registration may use a narrow
compiler-known bridge only if it preserves the same final registration
semantics.

## 5. Artifact-format requirements

TEST_CATALOG V1 is an implementation prototype, not the final artifact contract.

The compiler artifact specification must eventually own a versioned format
equivalent to:

~~~text
RuntimeTestCatalog
    ArtifactIdentity
    TestTargetIdentity
    stable RuntimeTestDescriptor records

private execution-entry table
    artifact-local TestEntryId -> generated adapter
~~~

The stable TestId must not be derived from the whole package content digest.
ArtifactIdentity/TestEntryId provide stale-build protection instead.

## 6. Stable identity requirements

Testing consumes existing stable package/module/declaration identity work.

The testing layer must not turn process-local ResolvedProjectId, raw ModuleId
arena identity, checkout path, or artifact digest into persistent TestId
identity.

If the owning stable-identity specifications cannot yet provide a required
stable declaration/callable reference, T14 must remain incomplete rather than
inventing a testing-only ontology.

## 7. Reflection requirements

Ordinary reflection may expose descriptive registration metadata but does not
become static runner authority.

No reflection-spec amendment is required merely to support catalog-first
testing unless new public descriptor fields are added beyond existing
declaration/attribute reflection.

## 8. Archon/CLI requirements

The CLI must preserve the distinction:

~~~text
--test NAME       integration target selector
FILTER            case/test text selector
--id TEST_ID      stable logical test selector
~~~

Any external Archon CLI specification must adopt the same semantics.

Raw TEST_CATALOG inspection is a debugging interface and should not define the
primary meaning of --list.

## 9. Source-test requirements

The current package-relative source fixture convention remains:

~~~text
<package>/tests/source/**/fixture.toml
~~~

It is independent from an authored [tests].path used by runtime integration
targets.

When the effective integration path is the default tests directory, the
tests/source directory is excluded from directory integration-root inference.

## 10. Ratification gate

The new testing architecture may be implemented experimentally on
feat-attributes, but the following are not fully ratified until their owning
specs agree:

~~~text
default [tests] world
autotests switch
inferred integration roots
production unit-test variants
TEST_CATALOG V2 / private TestEntry format
stable persistent TestId encoding
~~~

Implementation and documentation must report those as cross-spec pending rather
than treating an internal testing document as having silently overwritten an
external owner.
