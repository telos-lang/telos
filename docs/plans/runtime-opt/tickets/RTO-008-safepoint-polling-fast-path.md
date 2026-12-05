# RTO-008 — Make the idle safepoint path a cheap predicate

Priority: **P1**  
State: **OPEN / source-confirmed residual work**  
Existing owner: [OPT-012](../../optimization/tickets/OPT-012-interpreter-safepoints-and-execution-control.md)  
Depends on: RTO-001 counters; OPT-013 for precise byte accounting.

## Problem

The interpreter correctly centralizes collection and runtime progress at coherent safepoints. Current `run_until_inner` reaches:

- `check_execution_control()`;
- `service_gc_safepoint()`;

on interpreter-loop cadence.

OPT-012 already confirms two expensive subcases:

- allocation-limited execution periodically recomputes live estimated bytes by scanning the heap;
- reactor ingress is probed every dispatch iteration, with an OS readiness poll possible when active.

The optimization goal is **not fewer legal safepoints**. It is a cheap idle predicate and event-driven slow service.

## Target design

Conceptually maintain a compact pending-work word:

```text
GC_PENDING
REACTOR_INGRESS_PENDING
REACTOR_DEADLINE_DUE
CANCEL_PENDING
RESOURCE_SLOW_CHECK
SCHEDULER_PROGRESS
```

Common loop:

```rust
charge_exact_step_if_enabled();

if unlikely(self.pending_runtime_work() != 0) {
    self.service_runtime_work_safepoint()?;
}
```

Exact instruction/resource accounting remains as required. The pending word only avoids expensive service when no work exists.

## GC

Preserve:

- collection only at coherent safepoints;
- allocation merely latches pressure;
- exhaustive root enumeration;
- temp-root discipline for reentrant native calls.

With OPT-013 incremental byte accounting, allocation control can read an O(1) gauge. Do not perform a full heap refresh every N instructions.

## Reactor

Move from per-opcode polling to notification/deadline-driven service.

A race-safe model must handle:

1. producer enqueues completion;
2. producer sets pending/wakes consumer;
3. consumer drains queue;
4. consumer clears/rechecks pending without losing an enqueue racing with clear.

If OS readiness requires periodic poll while active, maintain a bounded instruction/time deadline rather than zero-timeout polling every opcode.

Mandatory service boundaries include:

- idle/blocking transition;
- explicit scheduler pump;
- timer deadline;
- external-progress wait;
- before sleeping;
- any existing semantic point that guarantees responsiveness.

## Cancellation/resource control

Do not batch away exact step semantics. If a configured limit says the Nth operation must stop, preserve that boundary.

Possible optimization:

- cheap `Option`/flag test in unrestricted mode;
- exact counter increment in controlled mode;
- slow allocation/time checks only when their cadence/flag requires.

Do not create a "fast run" API with subtly different termination semantics unless the mode distinction is explicit in the public execution contract.

## Interaction with RTO-007

If IP becomes loop-local, synchronize canonical frame state before entering slow safepoint service if diagnostics/cancellation can observe it.

The fast pending-bit test itself should not force a frame writeback.

## Instrumentation

Measure:

- safepoint iterations;
- slow-service entries;
- channel `try_recv`;
- OS polls;
- GC pending checks/taken;
- control checks;
- cancellation latency;
- reactor completion latency;
- timer lateness.

## Verification

Correctness workloads:

- no reactor sources;
- active worker completion;
- active pollable;
- timer;
- completion racing with drain/clear;
- cancellation;
- exact step limit;
- allocation limit;
- forced GC;
- fiber scheduling;
- native reentry;
- idle wait/wakeup.

Performance workloads:

- fiscal;
- tight no-call loop;
- pricing;
- active reactor benchmark separately.

## Acceptance

- idle normal execution performs no channel/OS poll per opcode;
- allocation-limited execution performs no periodic full-heap refresh;
- GC remains legal only at coherent safepoints;
- no lost completion/wakeup;
- p95/p99 event/cancellation latency stays within an explicit bound recorded in evidence;
- throughput improvement is measured separately from latency.

Do not trade event correctness or resource enforcement for benchmark throughput.
