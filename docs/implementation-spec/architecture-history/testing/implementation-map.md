# Current testing implementation map

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **informative implementation map**, revised 2026-11-23.

This page records the implementation currently present on `feat-attributes`.
It is intentionally explicit about compatibility bridges and remaining staging
work so architectural documents are not mistaken for already-complete behavior.

## 1. Package/test topology

`telos-modules` now derives a `PackageTestTopology` containing:

~~~text
production [lib] / [[bin]]
    -> synthesized library/binary unit-test variants

effective tests world
    -> authored [tests] when present
    -> derived <namespace>_tests / tests otherwise, but only when integration
       targets actually require it

explicit [[test]] targets
    +
convention-discovered tests/<name>.telos or tests/<name>/.telos
    -> integration targets

tests/source/**/fixture.toml
    -> independent source/toolchain lane
~~~

`autotests = false` suppresses inferred integration roots only. It does not
remove unit variants, explicit targets, or source fixtures. The derived tests
world is lazy so a package containing only unit/source tests does not fail on an
unused derived integration namespace.

Manifest `[[example]]` and `[[bench]]` remain ordinary package executable
target kinds and are distinct from declaration-level `@example` and
`@bench` registrations.

## 2. Static registration

The semantic registration pipeline recognizes four primary kinds:

~~~text
@test
standalone testkit @example
hypothesis @property
@bench
~~~

Testing markers, registration keys, and Hypothesis policy metadata are
authenticated through canonical testing-package project/declaration authority.
A same-spelled user declaration is not sufficient authority.

Common testing policy contributions such as tags, timeout, isolation, and skip
are folded onto the canonical primary registration. Hypothesis
`@example(value)`, property options, and parameter strategies remain property
policy rather than additional primary registrations.

Module functions can participate directly; static discovery does not require a
class wrapper.

## 3. Portable runtime catalog and private authority

The current direct-entry artifact split is:

~~~text
TEST_CATALOG_V2 schema V4
    public static descriptor/catalog
    target role
    StableTestId
    TestEntryId
    registration kind
    callable shape
    tags/common policy

TEST_ENTRIES schema V1
    private TestEntryId
        -> authenticated StableCallableRef

PORTABLE_EXECUTABLE
    executable target image
~~~

V4 registration kinds are `Test`, `Property`, `Bench`, and `Example`.
V4 target roles are library unit, binary unit, integration, manifest example,
and manifest benchmark.

`DIRECT_ENTRIES_V2` requires portable executable + V2 catalog + private entry
authority. Loading validates the private entry table against the public catalog
and resolves its stable callable references against the admitted semantic
generation. Public descriptor strings are not executable authority.

Schemas V1-V4 remain readable. V1/V2 retain their legacy package-bound
registration-ID semantics during rebind/roundtrip rather than being silently
upgraded into V3/V4 identity semantics.

## 4. Stable identity

Runtime static registrations use opaque 128-bit `StableTestId` values derived
from logical package identity, structured target role, canonical callable
provenance, and registration kind. The package component is package
name/version identity, not package source/artifact content.

Source fixtures use the same opaque `StableTestId` type through a separate
source-test hash domain over logical package identity and canonical
fixture-relative path. Runtime and source identities therefore share history and
explicit-ID tooling without colliding.

`ArtifactIdentity` names one concrete build generation.
`TestEntryId` is executable authority scoped to that artifact. Neither replaces
persistent StableTestId.

## 5. Planning and selection

Runtime V2 and source planning share a common case selector for:

~~~text
explicit StableTestId
∩ previous-failure history
∩ literal canonical-display filter
∩ deterministic shard
~~~

Runtime tag/kind constraints are structured runtime metadata restrictions
composed before sharding. Unknown explicit IDs are rejected. Filters and IDs
intersect; IDs do not override filters. Sharding consumes only candidates that
survive all earlier restrictions.

Bare `archon test` defaults to registration kinds:

~~~text
Test ∪ Example ∪ Property
~~~

and excludes `Bench`. `archon bench [FILTER]` is the benchmark-registration
view. `archon bench --bench NAME` explicitly selects a manifest `[[bench]]`
target. Unsupported modern selectors on legacy targets fail rather than being
silently ignored.

Static `--list` and `--catalog` do not execute source fixtures or V2 test
bodies. Source catalog output includes StableTestId. Case/execution selectors
that would otherwise be ignored by `--no-run` are rejected.

### Remaining planning gap

Archon still builds/plans/executes runtime targets and source fixtures
incrementally within selected packages. It has not yet frozen one complete
workspace-wide `WorkspaceTestCatalog` and `TestPlan` before the first
execution starts. That is the principal remaining orchestration-architecture
gap.

## 6. Direct execution protocol

For V2 direct execution Archon sends a positive
`TestExecutionRequestV1` containing only selected:

~~~text
StableTestId
TestEntryId
ordinal
~~~

plus run/artifact/target identity and root seed.

Before invocation, the loaded artifact validates protocol version, artifact and
target identity, TestId/entry binding, duplicate instances, and private adapter
authority.

The host owns the direct TestInstance lifecycle. It records exact run identity,
StableTestId, ordinal, suite/case projection, and exactly one host-authoritative
terminal outcome. A direct body cannot fabricate cases through legacy stdout
sentinels; malformed or identity-mismatched structured events are protocol
failures.

Isolation supports in-process VM reuse, fresh VM, and subprocess policy.
Subprocess supervision distinguishes:

~~~text
failure/timeout before TestStarted
body timeout after TestStarted
process hang after terminal event
~~~

rather than attributing every worker timeout to the test body.

## 7. Property execution

`@property` uses a private property-engine adapter. Property settings, fixed
Hypothesis examples, and parameter strategies are read through authenticated
Hypothesis package authority. Replay routes by stable logical TestId to the
current artifact/entry relationship.

Hypothesis `@example(value)` is distinct from standalone testkit
`@example`.

## 8. Benchmark execution

`@bench` uses the same static catalog/private-entry protocol but returns a
typed `DirectBenchmarkMeasurement` rather than printing measurement text from
guest code.

The current measurement records:

~~~text
warmup_iterations
measured_iterations
elapsed_nanoseconds
derived nanoseconds/iteration
~~~

Subprocess measurements travel on an Archon-owned control channel separate from
guest stdout and lifecycle events and are validated against the selected
StableTestId.

Current policy performs three warmups, then at least five measured invocations
for approximately five milliseconds with a 5000-iteration cap. Instance-method
measurement currently includes receiver construction per invocation.

Statistical samples, persisted benchmark baselines, regression thresholds,
configurable measurement policy, and machine benchmark reporters remain future
work.

## 9. Source lane

Source fixtures are discovered under:

~~~text
<package>/tests/source/**/fixture.toml
~~~

Filesystem discovery failures are infrastructure errors rather than silently
producing an empty test set. Individual malformed fixtures remain typed failed
fixture results.

Source fixtures participate in:

~~~text
canonical display filtering
StableTestId catalog output
explicit --id
--failed history
global deterministic --shard
common CaseRecord reporting/history
~~~

They remain native compiler/checker fixtures and do not need a successful
runtime artifact.

## 10. Events, supervision, and compatibility

Direct V2 events carry StableTestId and ordinal and are validated against the
selected TestInstance. Malformed structured event payloads are retained as
protocol errors.

The older testkit structured wire and `##archon-test` sentinel remain
compatibility inputs for legacy Harness execution only. Direct execution treats
guest stdout as ordinary output and never reconstructs static authority from
reflection.

Legacy Harness restart supervision still uses name-based exclusion. Direct V2
execution instead uses selected private entries and host-owned per-instance
lifecycle.

## 11. History

Archon's persisted state is explicitly schema-versioned. It stores failed
opaque StableTestIds and runtime target artifact-success history keyed by
package/version/target-role identity. Writes use a temporary file plus rename;
corrupt/unsupported state is diagnosed and ignored.

Migration from the old unversioned state preserves only safe failed StableTestIds
and deliberately discards ambiguous presentation-keyed target cache entries.

Richer duration/timestamp/flakiness history and semantic dependency-driven
changed-test selection remain future work.

## 12. Important implementation sources

~~~text
telos-modules/src/testing.rs
telos-semantic/src/testing_attribute.rs
telos-compiler-artifact/src/test_catalog_v2.rs
telos-compiler-artifact/src/test_entries_v1.rs
telos-core/src/modules/package_artifact.rs
telos-core/src/modules/package_executable.rs

archon/src/test_plan.rs
archon/src/test_identity.rs
archon/src/harness.rs
archon/src/supervise.rs
archon/src/source_test/
archon/src/cli.rs

packages/testkit/src/registration.telos
packages/testkit/src/event.telos
packages/testkit/src/wire.telos
packages/hypothesis/src/property/property.telos
~~~

## 13. Remaining compatibility bridges

The principal transitional surfaces are now:

- TEST_CATALOG V1 / legacy Harness planning and reflection discovery;
- testkit's older structural identity/event compatibility model;
- name-based legacy restart/exclusion variables;
- non-global workspace catalog/plan staging;
- target/artifact-level `--changed` rather than semantic per-test dependency
  evidence;
- limited persisted history/reporters;
- baseline benchmark measurement without statistical/baseline regression
  policy.

These are compatibility/completion tasks, not authority for new static
registration behavior.
