# RTO-007 — Registerize interpreter frame/IP state and reduce activation footprint

Priority: **P1**  
State: **OPEN / measure first**  
Depends on: RTO-001; implement after RTO-002/RTO-004 if their changes alter call-entry shape.  
Existing owner: PERF001 hot-path work.

## Problem

`run_until_inner` already hoists the active `Rc<Callable>`, but each interpreter iteration still reads canonical frame state to recover the active closure, IP and stack offset, and writes IP through the frame around control-flow operations.

Historical performance analysis in the repository identified frame/IP handling as a residual interpreter cost after earlier hot-path cuts. The current loop deliberately does **not** hoist IP under the closure-id guard because two frames/fibers can execute the same closure at different instruction pointers.

The next optimization must use frame identity, not closure identity.

## First measurement

RTO-001 should report:

- total dispatch iterations;
- frame changes;
- call/return frequency;
- fiber switches;
- native reentry transitions;
- exception/non-local-return transitions;
- time/sample share attributable to `run_until_inner` outside opcode bodies.

If the workload spends little time in loop mechanics after RTO-002/RTO-003, defer this ticket.

## Target model

Maintain a loop-local hot state tied to exact frame identity:

```rust
struct HotFrameState {
    identity: FrameIdentity,
    callable: Rc<Callable>,
    ip: usize,
    stack_offset: usize,
}
```

The identity must distinguish two activations of the same closure. Candidate sources:

- frame generation already minted by `new_call_frame`;
- depth + generation token;
- existing `FrameToken` semantics where appropriate.

Do not invent a pointer identity that becomes invalid on `Vec<CallFrame>` reallocation.

## Synchronization contract

The implementation must enumerate every transition that can change active frame state:

- source method call / frame push;
- ordinary return;
- non-local return;
- exception/control unwind;
- block/native nested `run_until`;
- native primitive that enters a frame;
- fiber switch/resume;
- scheduler root/child handoff;
- reactor completion that resumes work;
- any operation that truncates/replaces `self.frames`.

For each transition define whether hot state is:

1. stored to canonical frame then invalidated;
2. replaced from new top frame;
3. unchanged.

This transition table must be in code comments/tests before shipping.

## IP update strategy

The desired common loop:

```text
opcode = callable.code[ip]
ip += 1
execute opcode using local ip
```

Canonical frame IP is synchronized at boundaries that can observe or replace it.

However diagnostics, traceback, errors, interruption and GC may observe frame state. Audit every reader of `frame.ip` and determine whether it requires exact per-opcode canonical storage.

If asynchronous observation can only happen at safepoints, synchronize before slow safepoint service rather than every opcode.

## Hot/cold frame split

Only after measuring `CallFrame` footprint/cache effects, consider separating rarely-read metadata:

Hot candidates:

- closure;
- ip;
- stack offset;
- generation;
- minimal environment IDs needed by every call.

Cold candidates:

- caller source range;
- checked return boundary;
- callee return integrity;
- foreign receiver guard;
- capability/access metadata used only by special calls.

Do not split fields that are frequently used by ordinary activation merely to make the struct aesthetically smaller.

A sidecar must preserve one-to-one lifecycle and GC tracing.

## No unsafe first

The existing callable hoist deliberately uses `Rc` to avoid borrowing `self.heap` or using raw pointers. Continue that policy.

Do not introduce:

- raw pointer to frame in a reallocatable Vec;
- pointer to chunk without lifetime ownership;
- computed-goto-like unsafe dispatch as part of this ticket.

If safe registerization cannot measure, close the ticket rather than escalating to unsafe.

## Correctness tests

Mandatory:

- nested recursion in same closure/method;
- two fibers executing same closure at different IPs;
- call then immediate return;
- block call and non-local return;
- caught and uncaught exception;
- native reentry that enters source frame;
- checked return boundary;
- runtime type environment retained through frame;
- GC safepoint during active frame;
- cancellation/resource-control interruption;
- traceback/source span after failure.

## Structural gate

In the steady-state tight-loop case:

- no full frame copy/reload solely to obtain IP each opcode;
- callable remains hoisted;
- canonical IP synchronization count is proportional to defined transitions/safepoints, not blindly every instruction.

## Performance gate

Use:

- tight local arithmetic loop;
- bare send;
- fiscal Ecom benchmark;
- fiber same-closure stress;
- exception/non-local-return correctness workloads.

Report both throughput and any regression in error/interrupt latency.

## Stop condition

If frame/IP work is below measurement noise after higher-level call/operator optimizations, keep current simpler design. This ticket is not justification for a complex interpreter core without a measured gain.
