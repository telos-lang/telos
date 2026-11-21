# Test context, fixtures, resources, and cleanup

Status: **candidate normative specification for Telos NEXT**, established 2026-11-21.

This document defines common lifecycle guarantees without requiring one
particular fixture API.

## 1. TestContext

Every executing runtime TestInstance has an associated TestContext capability.
It may expose or back scoped helpers for:

~~~text
TestInstanceIdentity
stable TestId
TestRunIdentity
effective policy
deterministic seed root
deadline/cancellation observation
temporary filesystem resources
captured output and attachments
cleanup registration
engine-specific extension state
~~~

TestContext is execution authority and is not ordinary reflection metadata.

## 2. No ambient mutable testing singleton

The developer surface may provide a dynamically scoped accessor to the current
context, but code outside an executing test must not be able to mutate a global
"current test" object whose contents race between parallel tests.

**TEST-CONTEXT-INSTANCE-SCOPED.** Context state is associated with the exact
TestInstanceIdentity and remains correctly attributed under parallel execution.

## 3. Filtering and skip order

For static tests, selection and static skip policy are resolved before
test-scoped resources are acquired.

~~~text
catalog selection
    ->
effective skip/policy
    ->
execution admitted
    ->
test resources / fixture setup
    ->
body
~~~

**TEST-FILTER-BEFORE-FIXTURE.** A filtered-out static test performs no
test-scoped fixture setup, receiver construction, property generation, or body
work.

A statically skipped test likewise does not acquire ordinary test-scoped
resources unless a future fixture contract explicitly defines a skip-observation
hook.

## 4. Resource scopes

The execution architecture may maintain:

~~~text
run scope
target/process/VM scope
test-instance scope
engine sub-scope
~~~

User-facing fixture APIs should default to the narrowest practical scope.

Target-scoped state is observable shared state and therefore interacts with
parallelism and isolation; libraries must not silently promote a test-scoped
resource to target scope.

## 5. Cleanup

Cleanup registered by one TestInstance executes in reverse registration order
when the containing VM/process remains healthy enough to perform cleanup.

**TEST-CLEANUP-LIFO.** Test-scoped deferred cleanup is LIFO.

Cleanup runs after pass, ordinary assertion failure, raised guest error, or
cooperative cancellation when execution can continue safely.

A process crash may make in-process cleanup impossible; stronger isolation is
the mechanism for guaranteed external resource containment.

## 6. Setup and cleanup failures

Setup failure prevents the body from starting and produces a structured failed
or errored test outcome with phase = setup.

If the body already failed and cleanup also fails, the cleanup failure is
retained as secondary structured evidence rather than replacing the original
failure identity.

**TEST-CLEANUP-NONMASKING.** Cleanup failure does not erase an already-observed
primary body failure.

If cleanup is the only failure, it determines the terminal failed/errored
outcome with phase = cleanup.

## 7. Timeout phases

Where known, timeout/crash diagnostics distinguish at least:

~~~text
initialization
setup
body
cleanup
engine/shrink/replay phase
~~~

A host that cannot distinguish a more specific phase may report the narrowest
known enclosing phase; it must not invent precision.

## 8. Deterministic seed derivation

The common runner derives a test-instance seed from stable run seed material and
TestInstanceIdentity, not from scheduler execution order.

Conceptually:

~~~text
test seed = derive(run seed, stable TestId, ordinal)
~~~

Specialized engines may derive substreams from that seed.

**TEST-SEED-SCHEDULE-INDEPENDENT.** Reordering independently runnable tests does
not change the deterministic seed assigned to one TestInstance.

## 9. Output and attachments

Output intentionally attributed to a test is routed through its TestContext so
parallel execution cannot infer ownership merely from global line order.

Attachments registered during cleanup remain associated with the same instance
when cleanup succeeds.

## 10. Dynamic suites

Programmatic Suite/Harness APIs may implement richer suite-level setup/teardown.
Those facilities must map their case outcomes and resources into the common
TestInstance/event model and must not mutate the frozen static artifact catalog.
