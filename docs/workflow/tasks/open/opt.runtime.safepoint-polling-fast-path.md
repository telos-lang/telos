---
ticket_code: T0074
---

# opt.runtime.safepoint-polling-fast-path — Make idle safepoints cheap without weakening GC or execution control

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/vm/api.rs::check_execution_control and vm/runtime_intrinsic.rs::intrinsic_batching_allowed retain exact service boundaries.

**Remaining** Measure quiet reactor wake latency and throughput with idle, worker and pollable sources. Preserve exact step/deadline and GC-stress behavior and race coverage.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: **P1 after opt.runtime.ecom-attribution reprofile**  
Canonical owners: opt.runtime.interpreter-safepoints-and-execution-control execution control, reactor concurrency program, opt.heap.guest-allocation-and-collection/MEMM001 for heap accounting.

## Problem

Every interpreter iteration currently executes:

```text
check_execution_control()
service_gc_safepoint()
```

Current source shows three different costs.

### Execution control

When disabled, `check_execution_control` is a cheap Option branch.

When enabled, every opcode can pay:

- cancellation AtomicBool Acquire;
- step increment/limit;
- `Instant::now()` deadline check;
- allocation-limit logic.

With allocation limits, every 256 steps the current code calls `refresh_live_estimated_bytes()`, an O(heap) scan, because mutation accounting is not yet fully trustworthy.

### GC

`gc_due_at_safepoint` preserves the legal safepoint contract and optional stress cadence.

This is semantically load-bearing.

### Reactor

`service_gc_safepoint` also calls `reactor.poll_ingress_safepoint(32)` every opcode.

That function:

- performs a zero-timeout OS poll every opcode when any reactor registration is active;
- always probes the worker completion MPSC channel.

This is the first concrete optimization target.

## Recommended solution — normative

Do **not** replace all three concerns with one opaque "pending work" bit.

Implement three independent fast predicates so each semantic contract remains visible.

### 1. Keep disabled execution control as-is

```text
execution_control == None -> one predictable branch
```

Do not add atomics for executions that have no host budget/cancellation.

For the first opt.runtime.safepoint-polling-fast-path patch, keep exact step/cancellation/deadline behavior unchanged.

Allocation-budget scan removal belongs to opt.heap.guest-allocation-and-collection once continuous mutation-aware byte accounting is correct.

### 2. Keep GC safepoint legality unchanged

Continue checking the GC latch/stress cadence at the legal dispatch boundary.

Do not move collection into allocation or mid-opcode code.

A later micro-optimization can inline the common `!gc_pending && stress_disabled` predicate if measurement justifies it.

### 3. Make reactor ingress event/cadence driven

Introduce a reactor ingress signal plus a bounded poll cadence.

#### Worker/external completions

Replace raw cross-thread completion notification with a wrapper/shared signal:

```rust
struct ReactorIngressSignal {
    pending: AtomicBool,
    // existing mio Waker integration
}
```

Any worker/external completion producer must:

1. enqueue completion;
2. set `pending = true` with Release;
3. wake the poller when the VM can be blocked.

The VM safepoint checks the signal with Acquire and drains ingress only when set.

If `completion_sender()` is public/internal API returning a raw `Sender`, replace it with a sender wrapper so external producers cannot enqueue without setting the flag.

Use a lost-wakeup-safe clear-and-recheck protocol.

#### Pollables and timers

OS descriptor readiness cannot set the VM's flag without a separate polling thread.

When pollable registrations are active, use a small VM-local countdown, initially e.g. **256 bytecodes**, to bound nonblocking OS poll cadence. Timers are serviced at scheduler/idle completion-delivery boundaries (`drain_completions`).

On countdown expiry:

- perform zero-timeout poll;
- process due timer state as required;
- reset countdown.

Tune the constant using p95/p99 latency and throughput evidence; do not silently increase it later.

Worker-only workloads can respond immediately to the ingress flag without polling every bytecode.

## Reactor API target

Conceptually:

```rust
fn safepoint_ingress_due(&mut self) -> bool {
    if self.ingress_pending.swap(false, Acquire) {
        return true;
    }
    if self.has_pollable_or_timer_sources() {
        return self.poll_countdown_expired();
    }
    false
}
```

Then:

```rust
if self.reactor.safepoint_ingress_due() {
    self.reactor.poll_ingress_safepoint(32);
}
```

Exact ownership/naming should follow the reactor module.

Do not poll the MPSC channel merely to discover whether work exists when producers can signal it.

## Lost-wakeup protocol

A producer may race with the VM clearing the flag.

The consumer must use one of the standard safe patterns:

```text
drain
clear pending
Acquire/recheck queue or pending
if raced work exists -> drain again
```

or equivalent ordering proven for the chosen channel/waker design.

Add a high-iteration producer/consumer race test.

## Implementation checkpoint — 2026-12-07

The first reactor-ingress patch is implemented in the live `feat/const-data` worktree without changing execution-control or GC safepoint semantics:

- `WorkerCompletionSender` now owns completion queue publication, the Release `ingress_pending` signal, and the existing `mio::Waker`; callers can no longer obtain a raw completion `Sender` and bypass notification.
- VM safepoints perform one Acquire signal check. An idle pure-compute or worker-only safepoint performs zero MPSC `try_recv` probes and zero OS polls.
- `ReactorRegistry` maintains O(1) active counts per source family so worker registrations do not force pollable/timer work.
- pollable registrations advance a VM-local 256-safepoint countdown; a zero-timeout OS poll occurs only on cadence expiry and only while a pollable source is active. Timers are serviced at scheduler/idle completion-delivery boundaries (`drain_completions`).
- signaled worker ingress uses an AcqRel clear/drain/recheck loop. A producer racing the consumer clear leaves the signal set for the next drain; a batch-limited drain re-arms the signal before returning.
- runtime counters now distinguish signal checks, channel probes, OS polls, cadence expiries, drained completions, GC-due checks, active execution-control checks, actual deadline clock reads, allocation-refresh scans, and physical dispatch-loop iterations.
- `check_execution_control()` remains per logical opcode when ordinary dispatch is required. Cancellation, exact step limits, deadlines, and allocation-budget behavior are unchanged; `deadline_checks` increments only when `Instant::now()` is actually read.
- `gc_due_at_safepoint()` remains per logical opcode when ordinary dispatch is required, including GC-stress safepoint cadence.
- `VM::intrinsic_batching_allowed()` is the shared default-deny service-boundary contract consumed by opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion. It permits a short physical batch only when execution control is absent, no GC is pending, GC stress is disabled, the reactor has no active/pending progress source, and per-opcode trace/histogram instrumentation is compiled out.

Focused verification completed locally:

```text
cargo check -p telos-core --features runtime-counters                         PASS
cargo check -p telos-core --features runtime-counters,vm-trace,opcode-histogram PASS
reactor::tests::*                                                            20 passed
heap::gc_stress_tests::*                                                     5 passed
vm_execution_control::*                                                      5 passed
vm::runtime_counters::tests::*                                               2 passed
worker_ingress_signal_race_does_not_lose_completions                         PASS (4096 completions)
pollable_ingress_uses_bounded_safepoint_cadence                             PASS (256-safepoint boundary)
pure_compute_safepoint_avoids_channel_and_os_probes                          PASS
worker_only_idle_safepoint_avoids_channel_and_os_probes                      PASS
intrinsic_batching_policy_denies_active_execution_control_and_reactor_sources PASS
```

This checkpoint authorizes opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion dispatch elision only through the shared `intrinsic_batching_allowed()` predicate above; both optimizations fall back to ordinary logical dispatch when the predicate denies batching. It does **not** by itself authorize opt.runtime.intrinsic-micro-runs multi-intrinsic micro-runs, whose larger execution window remains separately evidence-gated. The quiet reactor latency/throughput benchmark in this ticket is still required before final performance acceptance.

## Execution-control follow-on

After opt.heap.guest-allocation-and-collection makes `live_estimated_bytes` mutation-aware and O(1), remove the every-256-step full heap refresh from allocation-budget enforcement.

Then allocation budget becomes:

```text
cheap current logical bytes read
 -> over limit?
      force one legal GC
      compare post-GC O(1) gauge
      terminate if still over
```

Do not remove the scan workaround before the byte gauge is correct for mutable capacity changes.

### Deadline checks

Do not cadence deadline checks in the first patch.

If opt.runtime.ecom-attribution shows `Instant::now()` is material under controlled execution, open a bounded-deadline subtask with an explicit maximum overshoot contract. Do not weaken deadlines incidentally while optimizing the reactor.

## Counters

Count per bytecode:

- reactor signal checks;
- worker-channel `try_recv`;
- zero-timeout OS polls;
- countdown-triggered polls;
- completions drained;
- GC due checks;
- collections;
- active execution-control checks;
- deadline clock reads;
- allocation full-heap refreshes.

## Latency benchmark

Run a CPU loop while an external worker completion arrives.

Measure:

- completion enqueue → guest observation latency;
- p50/p95/p99;
- loop throughput.

Repeat:

- no reactor source;
- worker-only source;
- timer;
- pollable descriptor;
- mixed sources.

The optimization is accepted only if throughput improves without violating the selected latency bound.

## Correctness tests

- worker completion race;
- completion just before/after flag clear;
- active pollable readiness;
- timer expiry;
- cancellation;
- exact step limit;
- deadline;
- allocation limit;
- GC stress mode;
- fiber scheduler;
- idle wait / wake-before-sleep race;
- native reentry.

## Structural acceptance

Pure compute with no active reactor source:

```text
worker channel probes / opcode -> 0
OS polls / opcode               -> 0
reactor slow service            -> 0
```

Worker-only active source with no completion:

```text
channel probes / opcode         -> 0
OS polls / opcode               -> 0
atomic ingress check            -> bounded cheap check
```

Pollable/timer source:

```text
OS polls -> cadence/event proportional, not opcode proportional
```

## Stop conditions

- Do not change GC safepoint legality.
- Do not make cancellation/deadline approximate in the first implementation.
- Do not remove allocation refresh until opt.heap.guest-allocation-and-collection accounting is correct.
- Do not add a background polling thread merely to avoid zero-timeout polls; that changes the concurrency architecture substantially.

## Plan ownership

[Plan](../../plans/optimization/data/evaluation/README.md) · [Ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

[Plan](../../plans/optimization/runtime/execution/README.md) · [Ticket register](../../plans/optimization/runtime/execution/tickets/README.md)

## Planning links

- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
