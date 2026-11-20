# Runtime execution, lifecycle, resources, and isolation

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

## 1. Execution from a plan

The runtime receives selected tests from Archon. It does not rediscover tests.

For each `PlannedRuntimeTest` the runtime:

```text
validate artifact/entry identity
acquire test resources
emit TestStarted
invoke private TestEntry
emit terminal event
release resources
```

## 2. `TestContext`

The common runtime context may provide:

```text
TestId
TestRunIdentity
effective policy
deadline/cancellation observation
deterministic run seed root
temporary filesystem capability
output/attachment sink
resource cleanup registry
```

`TestContext` is runtime authority. Reflection need not expose it.

## 3. Resource lifecycle

Conceptually:

```text
run resources
  suite/module resources
    test resources
      body
    release
  release
release
```

Cleanup after an ordinary failure is mandatory where the process/VM remains
alive.

## 4. Isolation policies

Representative policies:

```telos
data IsolationPolicy {
  InProcess,
  VirtualMachine,
  Subprocess,
}
```

A future runtime may add stronger policies without changing test declaration
identity.

## 5. Timeout semantics

A timeout is enforced by the execution layer.

- cooperative in-process execution may use cancellation/deadline checks;
- a non-cooperative hang requires VM/subprocess containment for guaranteed
  termination;
- a timeout is a structured outcome with phase information where known.

## 6. Crash semantics

A VM/subprocess crash belongs to the active `TestInstance` and produces a
structured crash result.

Where the platform permits it, metadata can include:

```text
signal/trap
exit status
runtime fatal category
captured output tail
```

## 7. Parallelism

Parallel scheduling must not change:

- `TestId`;
- event attribution;
- static policy;
- any testing engine's deterministic stream when that engine promises
  schedule-independent generation.

## 8. Dynamic tests

A dynamic child test receives a runtime child identity under a selected static
parent. It cannot appear retroactively in the pre-run static catalog.
