# Runtime execution, lifecycle, resources, and isolation

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

Lifecycle/resource semantics are defined further in
[fixtures-and-context.md](fixtures-and-context.md).

## 1. Execution from a plan

The runtime receives selected static tests from Archon. It does not rediscover
them through general reflection.

For each planned instance:

~~~text
validate artifact/TestId/TestEntryId
enter TestInstance context
acquire test resources
emit TestStarted
resolve private TestEntry
invoke generated/typed adapter
perform cleanup
emit/record exactly one terminal outcome
~~~

**TEST-STATIC-NO-RUNTIME-REDISCOVERY.** Static tests are invoked from the frozen
plan and private entry table. Scanning methods/attributes at runtime is not the
authoritative static runner path.

## 2. Target initialization

A runtime artifact may require module/target initialization before individual
tests execute.

Static listing does not perform this initialization.

If initialization fails before any TestStarted, the failure is target/runtime
infrastructure failure and is not attributed to an arbitrary test.

## 3. Generated execution adapters

The compiler/runtime may generate adapters:

~~~text
module function @test / standalone @example
    -> direct callable adapter

instance method @test / standalone @example
    -> receiver construction policy + callable adapter

@property
    -> property-engine adapter

@bench
    -> benchmark adapter returning a structured measurement

future custom test kind
    -> owning engine adapter
~~~

Adapters are private execution machinery and do not change TestId or create a
general reflective callable API.

## 4. TestContext

Each TestInstance has an associated TestContext containing or backing stable
identity, run identity, ordinal, effective policy, deterministic seed,
deadline/cancellation, temporary resources, output/attachments, cleanup, and
engine extension state.

Context state remains correctly attributed under parallel execution.

## 5. Resource lifecycle

Conceptually:

~~~text
run/target resources
  test setup/resources
    body / engine work
  LIFO cleanup
target release
~~~

Filtered/static-skipped tests perform no test-scoped setup.

Cleanup after ordinary body failure is mandatory where containment remains
healthy enough to continue. Cleanup failure does not erase a prior primary
failure.

## 6. Isolation

Representative policies are InProcess, VirtualMachine, and Subprocess.

Target boundaries are build/execution grouping boundaries, not the only
isolation mechanism. Changing isolation policy does not change logical TestId.

## 7. Timeout and crash semantics

A timeout is enforced by the execution layer/host according to effective
policy. Non-cooperative hangs require VM/subprocess containment for guaranteed
termination.

If containment terminates after TestStarted and before terminal outcome, the
host attributes the abnormal termination to that exact TestInstance and
synthesizes TimedOut, Crashed, or Cancelled.

Where known, outcomes report setup/body/cleanup/engine phase rather than
inventing more precision than the host has.

## 8. Parallelism and determinism

Parallel scheduling must not change TestId, TestInstance attribution, static
policy, or deterministic seed.

**TEST-SEED-SCHEDULE-INDEPENDENT.** Test-instance seed derivation is independent
of worker number, queue order, and target restart count.

## 9. Dynamic tests

A selected static or explicit dynamic parent may create runtime children.
Dynamic children are absent from the pre-run static catalog, cannot be
independently preselected before their parent starts, and still emit the common
event protocol.

Dynamic suites remain useful without becoming the static discovery mechanism.

## 10. Direct lifecycle authority

Under `DirectEntriesV2`, Archon owns the common TestInstance lifecycle
boundaries. It emits/records the selected instance's `TestStarted` and one
terminal outcome with exact run identity, StableTestId, ordinal, and canonical
case coordinates. A direct test body cannot manufacture additional common test
results by printing the legacy `##archon-test` sentinel, and body-emitted
test-lifecycle events are protocol errors rather than alternate authority.

Malformed structured events fail the protocol. Subprocess supervision
distinguishes failure before `TestStarted`, timeout after `TestStarted`, and
a worker that remains alive after its terminal event.

## 11. Benchmark execution result

A successful direct `@bench` produces a typed measurement containing warmup
iterations, measured iterations, and elapsed nanoseconds. Archon, not guest
stdout, owns benchmark rendering and future reporter/baseline integration.

The current baseline measurement policy performs three warmup invocations and
measures at least five invocations for approximately a five-millisecond window,
capped at 5000 measured invocations. It measures the complete registered
nullary invocation adapter. For an instance method that currently includes
ordinary receiver construction on each iteration. Setup-excluded benchmarks,
statistical sampling, baselines, and regression thresholds require explicit
future policy rather than hidden changes to this contract.
