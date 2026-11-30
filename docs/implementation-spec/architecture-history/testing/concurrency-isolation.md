# Testing concurrency, deterministic execution, and isolation architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative implementation architecture for Telos NEXT**, established 2026-11-21.

## 1. Separate concurrency domains

The architecture distinguishes:

~~~text
build concurrency
    compiling independent targets/dependencies

target concurrency
    executing independent runtime artifacts

test concurrency
    executing instances within/among targets

engine concurrency
    property/shrink or library-internal work
~~~

A single --jobs value may initially control more than one layer for
compatibility, but the internal model keeps them separate.

## 2. Scheduling unit

The common runtime scheduling unit is PlannedRuntimeTest/TestInstanceIdentity,
not a source module.

Tests may be batched by target for artifact loading without changing logical
identity or per-test policy.

## 3. Deterministic seeds

Archon/common runtime derives per-instance seed material from:

~~~text
run root seed
stable TestId
ordinal
domain/version
~~~

Never use worker index, queue position, start time, completion order, or target
restart count.

Specialized engines derive their own domain-separated substreams.

## 4. In-process execution

InProcess means the test executes within a VM/process that may also execute
other tests of the same target.

The architecture does not guarantee shared mutable state between tests. Tests
that depend on intentional shared process state must use an explicit fixture
contract rather than assuming scheduler order.

Parallel in-process execution is permitted only when TestContext, output
capture, current-test dynamic scope, cleanup registries, and runtime facilities
remain instance-safe.

## 5. VM isolation

VirtualMachine isolation gives the instance a fresh VM execution boundary while
remaining in the Archon process when supported.

Target/artifact loading may be cached outside the VM only if no mutable guest
state leaks across isolated instances.

## 6. Subprocess isolation

Subprocess isolation gives Archon an OS-process containment boundary suitable
for non-cooperative hangs, native crashes, or stronger environment control.

Process exit before TestStarted is infrastructure failure. Exit after
TestStarted without terminal event is attributed to the in-flight instance.

## 7. Timeouts

The effective timeout belongs to TestInstance policy.

Host-enforced containment timers start at the phase defined by policy. The
baseline case timeout covers setup/body/cleanup after the runner begins the
instance; target initialization may have a separate infrastructure timeout.

A timeout cancellation cannot become a normal pass even if guest cleanup emits
late output.

## 8. Restart semantics

When target-level containment is shared and one test kills/hangs the VM:

1. record/synthesize the exact abnormal terminal result;
2. mark completed planned instances complete;
3. create a fresh containment boundary;
4. send only still-pending instances;
5. never reuse scheduler position as identity or seed.

Restart is an implementation detail and does not increment ordinal.

## 9. Output attribution

Parallel output explicitly attached to a test flows through TestContext/event
channels. Raw process stdout that cannot be attributed remains target/run
output.

Reporters must not infer test ownership from interleaved line order.

## 10. Resource cleanup

In-process cleanup follows common LIFO/non-masking rules when the VM remains
healthy.

VM/subprocess isolation additionally relies on containment teardown for leaked
guest resources. External resources outside the containment boundary still need
explicit cleanup or lease semantics.

## 11. Scheduler fairness

No test may be permanently starved by repeated restarts of another test.
Schedulers must eventually attempt every pending instance unless run
cancellation or fail-fast policy intentionally terminates the plan.

Fail-fast is a plan/scheduler policy; it produces explicit cancellation/not-run
accounting rather than silently dropping pending tests.
