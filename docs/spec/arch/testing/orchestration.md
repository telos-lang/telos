# Archon testing orchestration architecture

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
interfaces; it does not need to pretend to be a runtime artifact.

## 8. Reporting

Reporters consume the common event/outcome model. JSON/JUnit/IDE renderers do
not parse arbitrary guest stdout to infer test identity.

Legacy sentinel parsing is an input compatibility adapter, not a semantic
reporting layer.
