# Archon testing integration

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

Archon is the testing orchestrator. It selects packages/targets, composes
catalogs, freezes plans, schedules execution, supervises containment, consumes
structured events, and renders/persists results. It does not define canonical
module membership, declaration identity, manifest defaults, registration
semantics, or callable execution semantics.

Identity and selection semantics are defined in
[identity-and-selection.md](identity-and-selection.md).

## 1. Orchestration pipeline

~~~text
resolve workspace/package selection
        |
derive effective test-target topology
        |
discover source-test descriptors
        |
build/load required runtime artifacts
        |
read RuntimeTestCatalog values
        |
form WorkspaceTestCatalog
        |
apply structured selectors/profiles/history/shards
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

The intended semantics are:

| Form | Selection |
|---|---|
| archon test | default eligible unit, integration, and source tests |
| --lib | library unit-test variant |
| --bin NAME | named binary unit-test variant |
| --test NAME | one named integration/explicit target |
| --tests | all integration-test targets |
| --runtime | runtime categories only |
| --source | source/toolchain tests only |
| `--kind example` | standalone executable `@example` registrations |
| `archon bench [FILTER]` | `@bench` registrations in ordinary eligible runtime test topology |
| `archon bench --bench NAME [FILTER]` | named manifest `[[bench]]` target; filter its V2 `@bench` registrations when available |

--test NAME is a target selector. It is not a case filter.

## 3. Test-level selection

After package/lane/target selection, Archon applies stable TestId, kind, tags,
history/changed/shard sets, and positional/--filter text selection.

The baseline text filter is a literal case-sensitive substring of the canonical
display projection.

All independent selectors compose as set restrictions. Unknown explicit TestId
is an error before launch.

Stable TestId, previous-failure selection, text filtering, and sharding are
lane-neutral for current static runtime/source descriptors. Kind/tag are runtime
registration metadata. `--changed` is currently a runtime target/artifact
selection mechanism rather than per-source-fixture dependency analysis.

## 4. Listing

**TEST-LIST-NO-BODIES.** Listing static runtime tests and source fixtures does
not invoke test bodies, target initialization, receiver construction, or
property generation.

Static listing reads catalogs/indexes. Dynamic children unavailable before
execution may be represented by their parent and are not fabricated.

Raw artifact TEST_CATALOG inspection is a debugging/introspection facility, not
the primary user-facing meaning of --list. Current `--catalog` also projects
source fixtures with their opaque StableTestIds so explicit source-ID selection
and history can use the same identity surface.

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

Build scheduling and test-execution scheduling are distinct concepts. The CLI
should ultimately expose separate build-job and test-job controls, for example
--jobs and --test-jobs, even if one compatibility control initially feeds both.

Tests may be grouped by target for artifact loading while per-test isolation
remains independent.

Per-instance deterministic seeds derive from run seed + stable TestId + ordinal,
not scheduler order.

## 7. Failure history and changed tests

Failure history keys stable TestId, not artifact-local TestEntryId. The current
persisted store is explicitly schema-versioned and uses structured
package/version/target-role keys for runtime target artifact-success history;
legacy ambiguous target cache keys are not migrated.

Changed-test selection may use semantic dependency/incremental evidence. When
evidence is incomplete, selection is conservative: run more tests rather than
omit a potentially affected test.

## 8. Replay

--replay identifies a stable logical test/engine and routes a versioned payload.

Archon resolves the current TestId to the current artifact/TestEntryId; the
specialized engine owns replay semantics.

## 9. Runtime request

For direct-entry artifacts, Archon sends a versioned selected-entry request
containing only planned instances for that target.

Name-based ARCHON_TEST_FILTER/DESELECT/EXCLUDE are compatibility transport, not
the final static protocol.

## 10. Reporters

Terminal, JSON, JUnit, IDE, and CI reporters consume structured outcomes/events.
Reporter selection cannot change test truth, plan selection, or execution
semantics.

## 11. Current implementation staging

The current implementation has converged the selector semantics substantially,
but it does not yet freeze one complete workspace-wide catalog before the first
test executes. Runtime target catalogs are built/planned per selected package
and source fixtures are then planned through the shared common selector
primitive. This preserves current selector semantics, but a future completion
step must move discovery/build products into one frozen workspace plan before
execution begins.

Static inspection modes reject execution-only policy, and selectors unsupported
by a legacy catalog fail explicitly rather than being silently ignored.
