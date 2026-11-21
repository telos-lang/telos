# Runtime execution, lifecycle, resources, and isolation

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

## 1. Execution from a plan

The runtime receives selected static tests from Archon. It does not rediscover
them through general reflection.

For each PlannedRuntimeTest:

~~~text
validate artifact/TestId/TestEntryId
acquire test resources
emit TestStarted
resolve private TestEntry
invoke generated/typed adapter
emit one terminal outcome
release resources
~~~

**TEST-STATIC-NO-RUNTIME-REDISCOVERY.** Static tests are invoked from the frozen
plan and private entry table. Scanning methods/attributes at runtime is not the
authoritative static runner path.

## 2. Generated execution adapters

The compiler/runtime may generate adapters to normalize source shapes:

~~~text
module function @test
    -> direct callable adapter

instance method @test
    -> receiver construction policy + callable adapter

@property
    -> property-engine adapter

future custom test kind
    -> owning engine adapter
~~~

Generated adapters are private execution machinery. They do not change TestId
or create a general reflective callable API.

## 3. TestContext

The common runtime context may provide TestId, TestRunIdentity, effective
policy, deadline/cancellation observation, deterministic seed root, temporary
filesystem capability, output/attachment sink, and cleanup registration.

TestContext is runtime authority; reflection need not expose it.

## 4. Resource lifecycle

Conceptually:

~~~text
run resources
  target/module resources
    test resources
      body
    release
  release
release
~~~

Cleanup after an ordinary failure is mandatory where the containing VM/process
remains alive.

## 5. Isolation

Representative policies are InProcess, VirtualMachine, and Subprocess. Stronger
isolation may be added without changing declaration or TestId semantics.

Target boundaries are build/execution grouping boundaries, not the only
available isolation mechanism.

## 6. Timeout and crash semantics

A timeout is enforced by the execution layer. Non-cooperative hangs require a
VM/subprocess containment boundary for guaranteed termination.

If a VM/process terminates after TestStarted and before a terminal test event,
the host attributes the abnormal termination to that active TestInstance and
synthesizes the appropriate TimedOut, Crashed, or Cancelled terminal outcome.

## 7. Parallelism

Parallel scheduling must not change TestId, event attribution, static policy, or
any engine's promised deterministic stream.

Build concurrency and runtime-test concurrency are separate scheduling
concepts.

## 8. Dynamic tests

A selected static or explicit dynamic parent may create runtime children.
Dynamic children receive child identities, are absent from the pre-run static
catalog, cannot be independently preselected before their parent starts, and
still emit the common event protocol.

Dynamic suites therefore remain useful without becoming the static discovery
mechanism.
