# Archon testing orchestration architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative implementation architecture for Telos NEXT**, revised 2026-11-21.

## 1. Archon boundary

Archon owns orchestration, not language identity.

Archon may resolve workspace/package selection, request effective test topology,
build required variants, load runtime catalogs, discover source descriptors,
compose WorkspaceTestCatalog, apply user selection/policy, schedule planned
work, supervise execution, consume structured events, persist history, and
render reports.

Archon may not define a competing manifest default, module graph, physical-name
normalizer, canonical declaration identity, test-registration rule,
subtype/dispatch relation, or reflection authority.

## 2. Workspace flow

~~~text
workspace/package resolver
        |
PackageTestTopology × N
        |
+-------+------------------+
|                          |
runtime target builds      source descriptor discovery
|                          |
RuntimeTestCatalog × N     SourceTestDescriptor × N
|                          |
+-------------+------------+
              |
      WorkspaceTestCatalog
              |
        selection algebra
              |
          TestPlan
              |
+-------------+-------------+
|                           |
runtime scheduler           source scheduler
|                           |
execution requests          structured outcomes
|                           |
structured events           |
+-------------+-------------+
              |
       common reporting/history
~~~

## 3. Selection

Selection is a pure planning concern over structured catalog descriptors,
history, dependency evidence, and the canonical display projection.

The normative set algebra is implemented by one selection engine rather than
independent target/runtime/source filters with subtly different semantics.

Static list is the zero-execution projection of this stage.

The current implementation shares one common case-selector primitive for
StableTestId, previous-failure history, literal text filtering, and sharding
across runtime V2 and source fixtures. Runtime kind/tag metadata is applied as a
lane-specific descriptor restriction before the common shard step. This
converges selector semantics while the whole-workspace catalog freeze described
above is still pending.

## 4. Target selectors

Target selectors such as library unit, named binary unit, named integration,
all integrations, runtime-only, and source-only resolve before case-level
filters.

--test NAME names an integration target. A module name is not implicitly a
target selector.

## 5. History

Failure history and timing/flakiness metadata key stable TestId plus schema/tool
version as needed, never artifact-local entry IDs alone.

Historical records cannot fabricate current executable entries; current
WorkspaceTestCatalog resolution remains required.

## 6. Changed-test selection

Changed-test selection may consume semantic dependency/incremental products.
Incomplete evidence broadens selection rather than omitting potentially affected
tests.

A topology change such as adding/removing a target root should conservatively
consider the affected package target set changed.

## 7. Scheduling and protocol

For each runtime target group, Archon builds a versioned selected-entry execution
request and applies isolation/timeout policy.

The source lane receives an equivalent planned subset through its native Rust
interfaces; it does not need to pretend to be a runtime artifact. Source
fixtures have opaque StableTestIds, participate in failure history/explicit-ID
selection/sharding, and are exposed by static catalog inspection.

## 8. Reporting

Reporters consume the common event/outcome model. JSON/JUnit/IDE renderers do
not parse arbitrary guest stdout to infer test identity.

Legacy sentinel parsing is an input compatibility adapter, not a semantic
reporting layer.

## 9. Remaining orchestration staging gap

Archon does not yet materialize every selected package's runtime catalogs plus
every source descriptor into one immutable workspace catalog before starting
execution. It currently builds/plans runtime targets and source fixtures within
each selected package while sharing selector/history state and a global shard
cursor.

The next orchestration completion should move the already-structured runtime and
source descriptors behind an explicit `WorkspaceTestCatalog` /
workspace-`TestPlan` freeze. No execution should start until explicit TestIds
have been resolved globally and the selected plan is fixed.
