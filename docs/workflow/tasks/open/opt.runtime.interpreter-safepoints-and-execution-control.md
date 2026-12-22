---
ticket_code: T0045
---

# opt.runtime.interpreter-safepoints-and-execution-control — Reduce interpreter polling and execution-control overhead

Priority: P0 for bounded execution; P1 for remaining loop throughput | State: OPEN | Evidence: source-confirmed periodic world scan and per-opcode polling | Dependencies: opt.heap.guest-allocation-and-collection accounting, opt.runtime.observability-and-performance-qualification metrics. Ownership: PERF001/PERF003, reactor and resource governance.

Audit: 2026-12-02, feat/const-data, HEAD b57dc17db6347a6f4e38e36ee6316f52ebc7a471 plus concurrent dirty source (106 status entries at start). Source review only; no new timing or test result. Names/line ranges refer to inspected checkout. Coordinate existing implementation programs; do not duplicate their completed work.

## Exact findings

- vm/dispatch.rs::run_until_inner (~3384) already hoists Rc<Callable> across same closure, gates vm-trace/opcode-histogram at compile time, keeps live frame ip. Do not undo or duplicate those optimizations. It still calls check_execution_control and service_gc_safepoint on every dispatch.
- vm/api.rs::check_execution_control (~603) when allocation limit is active calls heap.refresh_live_estimated_bytes every 256 steps; heap/mod.rs:345 sums every live object. On exceeded estimate it force-GCs then refreshes again, even though collect already recomputes. For S steps and average H live objects, periodic work can scale as O(S*H/256), even with no new allocation. Applies to allocation-limited mode, not all programs.
- vm/gc.rs::service_gc_safepoint (~326) calls reactor.poll_ingress_safepoint(32) every opcode. reactor/mod.rs:231 avoids OS poll when no active source, but always calls channel try_recv; active registration can lead to per-opcode nonblocking poll. Empty ingress checks and OS calls are source-confirmed; magnitude and latency constraints need measurement.
- Heap GC safepoint latching and fiber/frame authority are established correctness contracts; do not collect mid-opcode or hoist IP by closure alone. Existing fused InvokeLocal/InvokeConst are already present.

## Solution

First eliminate full-heap refresh from the budgeted hot path using opt.heap.guest-allocation-and-collection incremental accounted mutations and a precise limit contract. Check a cheap live-byte gauge and pending pressure latch at legal safepoints; if threshold exceeded, collect once, then read updated gauge, not another full traversal. Preserve baseline and exact resource termination semantics; if a sampled approximate gauge is intended, document bounded error and enforce hard limits on admitted allocations where specified. Retain slow debug audit recomputation for tests, not each 256th production opcode.

For reactor, split lightweight pending notification from actual poll/drain. Use a race-safe atomic/wakeup protocol for worker ingress (producer enqueue then publish pending; consumer drain and recheck without lost wakeups). Poll OS readiness at bounded instruction cadence or wall deadline when active, plus mandatory scheduler/blocking/idle/external-progress boundaries. Do not change event ordering, timer or cancellation semantics; measure event latency and fairness. Stale completions still drained, and no permanent sleep if completion arrives between flag clearing and queue read. Preserve exact GC pending check at each legal safepoint (cheap branch); decouple reactor cadence from GC eligibility.

Keep exact instruction budget charging in instrumented/limited execution; batching fuel can skip a required termination or count fused operations differently. Only consider dedicated no-control hot loop or block-level budget reservation after measuring branch cost and proving same step semantics, exception paths and fiber reentry. New superinstructions should be chosen from actual static-adjacent opcode histogram, not arbitrary execution-neighbor pairs. Preserve jump targets, source spans, stack maps, control/return checks and artifact encoding compatibility. No unsafe IP hoisting.

## Acceptance

- Allocation-limited pure loop on 100/1k/10k unrelated live objects: zero periodic heap scans, exact limit termination and allocation mutation detection; force collection once per pressure event, no extra gauge scan.
- Pure arithmetic/send loop: count ingress polls/try_recv/OS syscalls, compare normal release; active timer, pollable and worker loads: bounded observed completion delay, no lost or duplicate event, cancellation, stale completion, idle wake and fiber switching.
- Existing benchmarks/vm arith_send, bare_send, rest_fallback_send, fiber_churn/spawn; run with and without control, GC stress and opcode histogram separately. Measure throughput and p50/p95/p99 event latency, not only speed.
- Preserve step-limit boundary, allocation budget, native reentry, same-closure different-IP fiber switch, checked/exception/nonlocal return behavior. Do not count tracing build time as normal release performance. Keep new optimization logs separate per verified mechanism.


## 2026-12-03 architecture verification

**Verdict: CONFIRMED, with scope restricted to controlled execution and ingress polling.**

The dispatch loop still calls `check_execution_control` and `service_gc_safepoint` on each opcode back-edge. With no execution control, the former returns after a cheap option check. With an allocation limit, it still calls `refresh_live_estimated_bytes` every 256 charged steps, which scans all live objects. After forced GC it calls the full refresh again even though `Heap::collect` has just recomputed `live_estimated_bytes`.

`service_gc_safepoint` still calls `reactor.poll_ingress_safepoint(32)` on every dispatch. The reactor skips the OS readiness poll when there is no active source, but still probes the completion channel; with active pollables it can issue a zero-timeout OS poll per opcode.

This is source-confirmed polling/scanning work. Throughput and event-latency impact remain unmeasured. Preserve exact instruction-budget charging and legal GC safepoints; optimize accounting and ingress wakeup/cadence rather than weakening those semantics.

See `../audits/2026-12-03-architecture-verification/runtime-architecture.md` and `../audits/2026-12-03-architecture-verification/performance-attribution.md`.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/vm/dispatch.rs::run_until_inner calls check_execution_control and service_gc_safepoint before each logical dispatch. runtime_intrinsic.rs::intrinsic_batching_allowed gates short physical batches.

Existing batching does not by itself establish a general polling fast path. Qualify bounded cancellation, GC and reactor service and canonical frame state before changing cadence. No tests or builds were run for this review.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)
