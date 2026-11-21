# Archon testing orchestration architecture

Status: **authoritative implementation architecture for Telos NEXT**, established 2026-11-21.

## 1. Archon boundary

Archon owns orchestration, not language identity.

Archon may:

- resolve workspace/package selection;
- request effective test topology;
- build required target variants;
- load runtime catalogs;
- discover source descriptors;
- compose WorkspaceTestCatalog;
- apply user selection and effective policy;
- schedule planned work;
- supervise execution;
- consume structured events/outcomes;
- persist history and render reports.

Archon may not define a competing module graph, canonical declaration identity,
test-registration rule, subtype/dispatch relation, or reflection authority.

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
          TestPlan
              |
+-------------+-------------+
|                           |
runtime scheduler           source scheduler
|                           |
structured events           structured outcomes
+-------------+-------------+
              |
       common reporting/history
~~~

## 3. Selection

Selection is a pure planning concern over catalog descriptors and history or
dependency evidence. It must not require executing a test merely to discover
whether the test should have been selected.

Static list is the zero-execution projection of this stage.

## 4. Target selectors

Target selectors such as library unit variant, named binary variant, named
integration target, all integration targets, runtime-only, and source-only are
resolved before case-level filters.

A module name is not implicitly interpreted as a target selector.

## 5. History

Failure history and timing/flakiness metadata are keyed by stable TestId plus
tool/schema version as needed, never by artifact-local entry IDs alone.

Historical records referring to tests absent from the current workspace catalog
remain history; they cannot fabricate current executable entries.

## 6. Changed-test selection

Changed-test selection may consume semantic dependency/incremental products.
Incomplete evidence must broaden selection rather than omit potentially affected
tests.

## 7. Reporting

Reporters consume the common event/outcome model. JSON/JUnit/IDE renderers do
not parse arbitrary guest stdout to infer test identity.

Legacy sentinel parsing is an input compatibility adapter, not a semantic
reporting layer.
