# Current testing implementation map

Status: **informative implementation map**, audited against feat-attributes on 2026-11-21.

This page records the already-existing testing substrate so proposed topology
work is layered onto real implementation rather than described as if it already
existed.

## 1. Current runtime path

The current explicit-target path is approximately:

~~~text
Archon.toml
  [tests] development world
  [[test]] explicit target
        |
        v
telos-modules target/world resolution
        |
        v
Archon build
        |
        v
runtime artifact
   +---- TEST_CATALOG V1 prototype
   |
   +---- executable program
        |
        v
TestPlan prototype
        |
name/id selection + ARCHON_TEST_DESELECT
        |
        v
testkit Suite/Harness
        |
runtime reflection/discovery bridge for @test
        |
        v
System.hostEmit structured event channel
        |
        +---- legacy ##archon-test fallback
        |
        v
Archon HarnessSink/EventChannel
        |
        v
supervision + aggregation
~~~

Important implementation sources include:

~~~text
archon/src/test_plan.rs
archon/src/test_identity.rs
archon/src/harness.rs
archon/src/supervise.rs
telos-compiler-artifact/src/test_catalog.rs
packages/testkit/src/harness.telos
packages/testkit/src/suite.telos
packages/testkit/src/registration.telos
~~~

## 2. Existing compiler-issued catalog

TEST_CATALOG V1 can be read before loading the program. It carries a
package-digest-bound TestId prototype and string provenance including module,
owner, selector, and occurrence.

This already establishes the important direction:

~~~text
compiler-known registration
        ->
artifact metadata
        ->
pre-run Archon inspection
~~~

However V1 does not yet provide the final stable logical TestId / artifact-local
TestEntryId split, complete source/kind/policy descriptors, or direct generated
entry invocation.

## 3. Existing planning

Archon currently constructs a pre-run plan from TEST_CATALOG where available.
The prototype sends deselected display names to the guest runtime and verifies
catalog entries against the artifact before launch.

This is a bridge toward direct selected-entry execution. Name matching is not
the final execution authority.

## 4. Existing structured transport

testkit emits structured versioned events through System.hostEmit. Archon
decodes those events into case records. The sentinel record parser remains a
compatibility adapter.

Therefore structured event semantics should be evolved rather than replaced.

## 5. Existing supervision

Archon tracks TestStarted/terminal events. A watchdog can cancel the VM after a
case timeout. If the target terminates while a case is in flight, Archon
attributes timeout/crash/cancellation to that case and restarts the target while
excluding completed/abnormal cases.

This is target-level containment with case-level attribution. Future per-test
VM/subprocess isolation can replace the containment mechanism without changing
TestId/event semantics.

## 6. Existing source lane

The source lane discovers:

~~~text
tests/source/**/fixture.toml
~~~

before compilation, materializes fixtures, invokes the compiler/checker, matches
structured diagnostics, and reports source outcomes.

Important sources include:

~~~text
archon/src/source_test/mod.rs
archon/src/source_test/fixture.rs
archon/src/source_test/materialize.rs
archon/src/source_test/matcher.rs
~~~

This lane already demonstrates that source-test discovery is independent from
runtime artifact production.

## 7. Compatibility bridges to retire

The following are transitional rather than architectural endpoints:

- exhaustive explicit [[test]] enumeration for ordinary integration targets;
- authored runner modules whose only job is Harness.register + Harness.run;
- Suite/case names as static execution keys;
- runtime Behavior.methods/@test scans as static discovery;
- ARCHON_TEST_DESELECT and ARCHON_TEST_FILTER name transport for static tests;
- package-digest-derived TestId as persistent logical identity;
- legacy sentinel records;
- successful-target "reported no cases; did you call Harness.run?" heuristics.

Migration ordering is defined in ../../next/testing/migration.md.
