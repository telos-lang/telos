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


## Separate three different polling concerns

Current loop-level service combines concerns that have different correctness requirements.

### GC pressure

Needs:

- coherent safepoint;
- prompt enough service to bound heap growth.

Does not require channel/OS polling.

### Execution control

May include:

- exact instruction step budget;
- allocation budget;
- cancellation;
- perhaps time/deadline policy.

Step charging can be exact every opcode while expensive budget work is conditional.

### Reactor/scheduler progress

Needs bounded external-event latency, not necessarily per-opcode OS polling.

The optimized design should not retain one monolithic helper merely because the current implementation has one call site.

## Pending-work word implementation

A possible representation:

```rust
bitflags! {
    struct RuntimeWork: u8 {
        const GC = 1 << 0;
        const REACTOR = 1 << 1;
        const CANCEL = 1 << 2;
        const RESOURCE = 1 << 3;
        const SCHEDULER = 1 << 4;
    }
}
```

This is conceptual. If atomics are unnecessary because all mutation occurs on the VM thread except producer wakeups, separate:

- VM-local bitset;
- atomic reactor/cancellation notification.

Avoid making every opcode perform multiple atomic loads if one combined cheap read can suffice.

## Reactor race protocol

The implementation should document a lost-wakeup-proof algorithm.

A common pattern:

```text
producer:
  enqueue completion
  set pending flag
  wake VM if sleeping

consumer:
  drain queue
  clear pending
  memory fence / recheck queue or flag
  if raced enqueue -> continue drain
```

Exact ordering depends on channel implementation.

Write a stress test with many producer/consumer races. A performance optimization that occasionally strands a completion is unacceptable.

## Poll cadence

If active OS pollables need periodic zero-timeout polling because no producer can set a flag, use a deadline/counter.

Examples:

- every N bytecodes;
- every M microseconds;
- at backward branches/calls plus idle boundaries.

The choice should be driven by latency measurements. A hybrid time/instruction cadence may be best.

Do not choose N from intuition and stop there.

## Allocation budget integration

OPT-012/013 identify the worst case: periodic full-heap byte refresh.

After continuous logical accounting exists, `check_execution_control` should read:

```text
current_live_logical_bytes
current_allocated_since_gc
configured_limit
```

in O(1).

If over threshold:

1. latch GC/limit work;
2. service at safepoint;
3. collect once if policy allows reclamation;
4. evaluate post-GC gauge;
5. raise typed resource error if still over.

No second O(H) recount should be necessary.

## Exact step accounting

If fused bytecodes count as one VM instruction today, preserve that contract unless the resource specification says logical operations rather than bytecodes.

Do not optimize by charging every N instructions in bulk if an error/limit must trigger at an exact boundary.

A cheap decrement/check can remain per opcode while reactor/GC work becomes event-driven.

## Latency benchmark design

Create a benchmark where a worker completion arrives while the VM runs a long arithmetic loop.

Measure:

- completion-to-observation latency;
- p50/p95/p99;
- loop throughput.

Repeat with:

- no active source;
- one active pollable;
- many completions;
- timer.

This produces the throughput/latency curve needed to select cadence.

## Interaction with sleeping/idle VM

Before the VM blocks waiting for external work, it must:

- publish sleeping state;
- recheck pending notifications;
- avoid race where a completion arrives just before sleep.

Reuse existing reactor wake primitives rather than inventing a second sleep protocol.

## Structural success

The strongest evidence is:

```text
normal idle arithmetic:
  service_gc_safepoint calls: may remain logical safepoint count
  reactor channel probes: near 0 / cadence-bound
  OS polls: 0 unless active deadline due
  full heap refreshes: 0

active reactor:
  polls proportional to selected cadence/events, not bytecodes
```
