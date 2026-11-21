# Current testing implementation map

Status: **informative implementation map**, revised 2026-11-21.

This page records the existing substrate on feat-attributes so future testing
work is layered onto real code instead of described as already complete.

## 1. Current manifest/target model

telos-modules currently models:

~~~text
production world
[tests] DevelopmentWorld only when authored
Manifest.tests = explicit [[test]] targets
~~~

Current validation requires [tests] when [[test]] targets exist. Development
worlds use normal dependencies + dev-dependencies + the package library when
[lib] exists.

archon/src/target.rs uses a local TargetId containing package, TargetKind, and
name, which already avoids treating name alone as globally unique.

This is the right shape to evolve, but automatic roots/default test worlds and
unit variants do not yet exist.

## 2. Current runtime path

~~~text
Archon.toml explicit [[test]]
        |
telos-modules development world
        |
Archon build
        |
runtime artifact
   +---- TEST_CATALOG V1
   |
   +---- executable program
        |
TestPlan V1
        |
name/id selection + ARCHON_TEST_DESELECT
        |
testkit Suite/Harness
        |
runtime TestCatalog.discover reflection bridge
        |
System.hostEmit structured event channel
        |
legacy ##archon-test fallback
        |
Archon EventChannel/HarnessSink
        |
supervision + aggregation
~~~

Important sources:

~~~text
archon/src/target.rs
archon/src/cli.rs
archon/src/test_plan.rs
archon/src/test_identity.rs
archon/src/harness.rs
archon/src/supervise.rs
telos-modules/src/manifest.rs
telos-compiler-artifact/src/test_catalog.rs
packages/testkit/src/identity.telos
packages/testkit/src/harness.telos
packages/testkit/src/suite.telos
packages/testkit/src/registration.telos
~~~

## 3. Current TEST_CATALOG V1

V1 can be read without loading the program. It contains:

~~~text
package_digest
entry u32
128-bit TestId derived from package_digest + string target provenance
display_name
module string
owner class string
selector string
occurrence
~~~

The section is canonically sorted and validates TestId/entry consistency.

This gives useful artifact freshness protection, but its TestId changes with
package digest and therefore cannot be the final persistent history/replay/IDE
identity.

V1 also lacks stable target identity, source span, kind/tags/policy, and a
generated private direct-entry adapter table.

## 4. Current pre-run planning

archon/src/test_plan.rs builds a plan from V1 and can select by name filter or
V1 ID. It verifies the catalog again before launch.

Only deselected display names travel into the guest through
ARCHON_TEST_DESELECT. Hand-registered Suite cases remain outside the static
catalog and use runtime filtering.

This is CatalogPlanningV1, not DirectEntriesV2.

## 5. Current reflection bridge

packages/testkit/src/registration.telos defines @test, reflects
Behavior.methods, checks method attributes, creates TestDescriptor values,
constructs a fresh class instance per selected case, and invokes DynamicMethod.

This path currently requires class methods because module-function attribute
support/registration is not yet the completed canonical route.

It is a migration bridge and must not remain static runner authority after
direct TestEntry adapters exist.

## 6. Current structured transport

testkit emits versioned structured events with System.hostEmit. Archon decodes
them and can also parse legacy sentinel records.

Structured event semantics should be evolved, not replaced. The missing piece
is full stable TestInstance identity rather than suite/case text alone.

## 7. Current supervision

Archon tracks TestStarted/terminal events. A watchdog can cancel the VM after a
case timeout. On abnormal termination with a case in flight, Archon attributes
timeout/crash/cancellation to that case and restarts while excluding completed
cases via ARCHON_TEST_EXCLUDE.

This is valid target-level containment with case attribution, but the final
direct protocol should restart using only pending selected entries.

## 8. Current source lane

The source lane discovers package-relative:

~~~text
tests/source/**/fixture.toml
~~~

then validates/materializes fixtures, invokes compiler/checker, matches
structured diagnostics, and reports typed source results.

It is independent of [tests].path and already demonstrates why source tests do
not belong in a successful runtime artifact.

## 9. Current CLI semantics

Current archon test exposes lane, target, filter, --no-run, seed, timeout,
runtime --list, raw --catalog, and V1 --id selection.

The implementation still uses explicit Manifest.tests to determine runtime
targets.

The target design retains useful compatibility flags while changing the source
of truth to effective topology + WorkspaceTestCatalog.

## 10. Compatibility bridges to retire

Transitional mechanisms include:

- exhaustive explicit [[test]] enumeration;
- mandatory authored [tests] world for runtime tests;
- authored runner modules whose only work is Harness.register + Harness.run;
- Suite/case strings as static execution keys;
- Behavior.methods/@test scans as static discovery;
- ARCHON_TEST_FILTER/DESELECT/EXCLUDE for static selection;
- package-digest-derived TestId as persistent identity;
- legacy sentinel records;
- "reported no cases; does its entry call Harness.run?" heuristics;
- runtime --list that launches a target to enumerate static cases.

Migration ordering is defined in ../../next/testing/migration.md and
compatibility capability rules in compatibility-migration.md.
