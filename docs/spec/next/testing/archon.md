# Archon testing integration

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

Archon is the testing orchestrator. It selects packages and targets, composes
catalogs, freezes plans, schedules execution, supervises containment, consumes
structured events, and renders/persists results. It does not define canonical
module membership, declaration identity, test registration semantics, or
callable execution semantics.

## 1. Orchestration pipeline

~~~text
resolve workspace/package selection
        |
derive effective test-target topology
        |
discover source-test descriptors
        |
build/load required runtime test artifacts
        |
read RuntimeTestCatalog values
        |
form WorkspaceTestCatalog
        |
apply filters/profiles/history/shards
        |
freeze TestPlan
        |
schedule runtime + source lanes
        |
consume structured events/outcomes
        |
render/persist/report
~~~

Runtime and source lanes remain execution-distinct while sharing logical
identity, selection, history, and reporting.

## 2. Target selection

The intended target-selection semantics are:

| Form | Selection |
|---|---|
| archon test | default eligible runtime and source tests for selected package/workspace |
| --lib | synthesized library unit-test variant |
| --bin NAME | named binary unit-test variant |
| --test NAME | one named integration/explicit test target |
| --tests | integration-test targets |
| --runtime | runtime test categories only |
| --source | source/toolchain tests only |

The exact implemented spelling may stage over time, but these categories must
not collapse into module-per-target discovery.

## 3. Filters and explicit identities

A positional filter and compatibility --filter form may select over canonical
display projections. Explicit TestId selection uses stable logical test
identity.

Selection occurs against WorkspaceTestCatalog before static runtime invocation.

## 4. Listing

**TEST-LIST-NO-BODIES.** Listing statically registered runtime tests and source
fixtures does not invoke test bodies or user-authored runner initialization.

Static listing reads catalogs/indexes. Dynamic children that do not exist before
execution may be represented by their static parent rather than discovered by
running it.

Raw artifact-catalog inspection is a debugging/introspection facility, not the
primary user-facing meaning of test listing.

## 5. Policy and profiles

Effective policy precedence is:

~~~text
test-kind defaults
    <
project/Archon profile
    <
declaration policy
    <
explicit CLI/TestPlan override
~~~

Archon freezes the result into the plan.

## 6. Scheduling

Build scheduling and test-execution scheduling are distinct. A CLI may expose
separate build-job and test-job controls.

Tests may be grouped by target for artifact loading while still using per-test
isolation policy.

## 7. Failure history and changed tests

Failure history is keyed by stable TestId, not artifact-local TestEntryId.

Changed-test selection may use semantic dependency/incremental evidence. When
such evidence is incomplete, selection is conservative: run more tests rather
than omit a potentially affected test.

## 8. Replay

Replay identifies the owning test engine and routes a versioned payload to it.
Archon owns lookup, storage policy, and execution routing; specialized engines
own their replay semantics.

## 9. Reporters

Terminal, JSON, JUnit, IDE, and CI reporters consume structured outcomes/events.
Reporter selection cannot change test truth, plan selection, or execution
semantics.
