# Test planning, execution, and supervision architecture

Status: **authoritative implementation architecture for Telos NEXT**, established 2026-11-21.

## 1. Planning boundary

Archon plans after runtime catalogs and source descriptors are available and
before static runtime invocation.

~~~text
WorkspaceTestCatalog
        |
selectors / filters / profiles / history / shards
        |
effective policy resolution
        |
frozen TestPlan
~~~

The plan is the execution authority boundary for static tests.

## 2. Runtime grouping

Planned runtime tests may be grouped by artifact/target to minimize loading and
share target-level resources. Grouping does not change logical TestId or
per-test isolation policy.

Build parallelism and test-execution parallelism are distinct scheduler inputs.

## 3. Direct entry invocation

The final static path is:

~~~text
PlannedRuntimeTest
        |
validate ArtifactIdentity
        |
resolve TestId + TestEntryId
        |
acquire generated adapter
        |
TestStarted
        |
invoke
        |
terminal event
~~~

No reflected method scan or Suite-name lookup participates in this path.

## 4. Supervision

The current implementation supervises one VM target, observes TestStarted and
terminal events, and can restart after timeout/crash while excluding completed
cases.

This is a valid containment implementation so long as it preserves exact
terminal accounting and does not duplicate already completed tests.

Future execution policies may allocate a fresh VM or subprocess per test
without changing plan/catalog semantics.

## 5. In-flight abnormal termination

The host tracks the last started test instance without a terminal outcome.

If containment terminates, the host synthesizes one abnormal terminal result for
that instance before restarting or ending the run.

A crash before any TestStarted is a target/run infrastructure failure rather
than being attributed to an arbitrary test.

## 6. Dynamic children

When a selected test creates dynamic children, those children are runtime
observations beneath the selected parent. They are not inserted into the frozen
TestPlan.

## 7. Completion accounting

For static runtime tests, a completed run must reconcile planned selected
entries with terminal outcomes. Missing or duplicate terminal outcomes are
runner/protocol errors unless explicitly accounted for by cancellation semantics.

This replaces heuristics based on whether arbitrary output happened to contain
Suite records.
