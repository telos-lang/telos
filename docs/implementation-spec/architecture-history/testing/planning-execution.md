# Test planning, execution, and supervision architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative implementation architecture for Telos NEXT**, revised 2026-11-21.

## 1. Planning boundary

Archon plans after runtime catalogs and source descriptors are available and
before static runtime invocation.

~~~text
WorkspaceTestCatalog
        |
structured selectors / filters / profiles / history / shards
        |
effective policy resolution
        |
frozen TestPlan
~~~

The plan is the execution authority boundary for static tests.

## 2. Plan identity

Every PlannedRuntimeTest carries stable TestId, exact ArtifactIdentity,
TestEntryId, ordinal, and effective policy.

Plan construction assigns repeat ordinals before scheduling. Scheduler/restart
order never changes them.

## 3. Runtime grouping

Planned runtime tests may be grouped by artifact/target to minimize loading and
share target-level resources. Grouping does not change logical identity or
per-test isolation policy.

Build parallelism and test-execution parallelism are distinct scheduler inputs.

## 4. Direct entry invocation

The final static path is:

~~~text
PlannedRuntimeTest
        |
TestExecutionRequest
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

The request protocol is specified in
[plan-runtime-protocol.md](plan-runtime-protocol.md).

No reflected method scan or Suite-name lookup participates in this path.

## 5. Supervision

The current implementation supervises one VM target, observes TestStarted and
terminal events, and can restart after timeout/crash while excluding completed
cases.

This remains a valid compatibility containment implementation so long as it
preserves exact terminal accounting and does not duplicate completed tests.

Direct-entry restart rebuilds a selected-entry request for only the pending
instances rather than sending guest-side exclusion names.

## 6. In-flight abnormal termination

The host tracks the started instance without a terminal outcome.

If containment terminates, the host synthesizes one abnormal terminal result for
that instance before restarting or ending the run.

A crash before any TestStarted is target initialization/infrastructure failure,
not arbitrary test failure.

## 7. Fixtures and cleanup

Filtered/skipped tests acquire no test-scoped resources. Setup, body, cleanup,
and engine phases map into the common TestContext/fixture rules.

Cleanup failures are retained without erasing a prior primary failure.

## 8. Dynamic children

When a selected test creates dynamic children, those children are runtime
observations beneath the selected parent. They are not inserted into the frozen
TestPlan.

## 9. Completion accounting

For static runtime tests, a completed run reconciles planned selected instances
with terminal outcomes. Missing/duplicate terminal outcomes are protocol/runner
errors unless explicit cancellation accounting explains them.

This replaces heuristics based on whether arbitrary output happened to contain
Suite records.
