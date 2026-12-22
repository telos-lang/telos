---
ticket_code: T0073
---

# opt.bytecode.interpreter-frame-registerization — Eliminate full CallFrame hot-loop copies; localize IP only if proven necessary

Priority: **P1 after reprofile**  
State: **OPEN / measurement-gated**  
Depends on: opt.runtime.ecom-attribution; opt.runtime.safepoint-polling-fast-path before any aggressive local-IP design.  
Canonical owner: PERF001/U-HOTPATH.

## Problem

`run_until_inner` already performs the successful first-generation optimization:

- hoists `Rc<Callable>`;
- guards it by active closure identity;
- intentionally keeps `ip` and `stack_offset` canonical in the live frame.

Current source still executes:

```rust
let frame = *self.frames.last().unwrap();
let closure_id = frame.closure;
let ip = frame.ip;
let stack_offset = frame.stack_offset;
...
self.frames.last_mut().unwrap().ip += 1;
```

`CallFrame` is a large `Copy` record containing call context, source metadata, generation, non-local-return state, type/conformance environments and checked-return boundaries.

The source-level copy may or may not become a real 100+ byte machine copy after LLVM optimization. That must be established before a risky frame-state rewrite.

## Recommended solution — normative

### Stage A — remove the full-frame source copy only

This is the first implementation.

Replace the whole-record copy with a narrow scoped read:

```rust
let frame_index = self.frames.len() - 1;
let (closure_id, ip, stack_offset, generation) = {
    let frame = &self.frames[frame_index];
    (frame.closure, frame.ip, frame.stack_offset, frame.generation)
};
```

Read only fields actually needed by the dispatch prefix.

Continue updating canonical `frame.ip` exactly as today.

Do not change fiber, traceback, exception or safepoint semantics in Stage A.

Then inspect optimized assembly/profile and benchmark.

### Stage B — local IP cursor only if Stage A evidence still shows frame/IP traffic

Do **not** implement Stage B merely because local IP looks conventional for interpreters.

If needed, use existing activation identity:

```text
(current fiber ObjRef, frame index, frame generation)
```

not closure identity.

Conceptually:

```rust
struct ActiveFrameCursor {
    fiber: ObjRef,
    frame_index: usize,
    generation: u64,
    closure: ObjRef,
    callable: Rc<Callable>,
    ip: usize,
    stack_offset: usize,
}
```

The VM already has monotonic frame generations and `FrameToken`; do not invent another activation-ID system.

## Why Stage B is coupled to opt.runtime.safepoint-polling-fast-path

Canonical `frame.ip` is observable by:

- traceback/error capture;
- resource termination;
- calls/reentry;
- exception unwind;
- non-local return;
- fibers;
- diagnostics.

Today execution-control and safepoint service occur every opcode before execution.

A local IP that writes back every opcode before those services gains little.

opt.runtime.safepoint-polling-fast-path should first make slow service conditional. Then Stage B can keep IP local across pure same-frame stretches and synchronize at real observation/transition boundaries.

## Stage B synchronization contract

If Stage B proceeds, enumerate every bytecode/control path and classify it.

### Must synchronize before operation

Any operation that may:

- push/replace/truncate frames;
- call native code that re-enters;
- raise/propagate an error visible to traceback;
- switch/yield a fiber;
- perform non-local return;
- enter a slow runtime service that may terminate execution;
- expose stack-walk/debug state.

### Can remain local

Only bytecodes proven not to observe canonical frame state and not to transfer execution.

Do not use a runtime generic `needs_sync()` branch on every opcode if it costs as much as the write being removed. Prefer explicit synchronization in the relatively cold/complex opcode arms or generated classification that the optimizer can fold.

## Same-closure recursion/fiber hazard

Never key local IP by closure.

Counterexample:

```text
frame A: closure C, ip 20
recursive call
frame B: closure C, ip 0
```

and two fibers can run the same closure at different IPs.

Frame generation + index + current fiber identity avoids that ambiguity.

## No hot/cold CallFrame split in this ticket

Do not simultaneously split `CallFrame` into multiple allocations/records.

A split can:

- increase pointer chasing;
- complicate tracing/walk/debugging;
- make frame push/pop slower.

Only open that work if frame construction/cache-line measurements after Stage A/B justify it.

## Measurements

Before Stage A record:

- `size_of::<CallFrame>()`;
- release assembly around the loop if practical;
- dispatch-loop samples;
- no-call tight loop throughput;
- fiscal;
- pricing.

After Stage A compare the same.

If assembly already keeps only the needed fields in registers and timing is neutral, close opt.bytecode.interpreter-frame-registerization as compiler-effective registerization.

## Correctness tests

Stage A should be semantically mechanical but still run:

- recursion;
- same-closure recursion;
- runtime error source span;
- divide/operation error span;
- exception catch/unwind;
- non-local return;
- native reentry;
- fiber switch/resume;
- two fibers in same closure at different IPs;
- checked return boundary;
- generic/conformance environments.

Stage B additionally needs explicit canonical-IP assertions around every transition.

## Structural acceptance

Stage A:

```text
source-level full CallFrame copy per opcode -> 0
canonical ip update semantics               -> unchanged
```

Stage B, if executed:

```text
canonical frame.ip writes in pure hot loop -> materially reduced
synchronizations                            -> proportional to observation/transition boundaries
```

## Stop conditions

- If optimized assembly shows no full-frame copy and timing is neutral, stop.
- Do not implement unsafe raw pointers into `Vec<CallFrame>`.
- Do not hoist IP under the existing closure-only guard.
- Do not combine this ticket with computed-goto/threaded dispatch.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/vm/dispatch.rs::run_until_inner still reads `let frame = *self.frames.last().unwrap()` after the service calls. Only the callable is hoisted under closure identity.

Stage A can narrow the read while retaining canonical IP. Stage B requires activation identity and observation-boundary evidence; optimized machine-copy cost remains unmeasured. No tests or builds were run for this review.

## Plan ownership

[Plan](../../plans/optimization/runtime/execution/README.md) · [Ticket register](../../plans/optimization/runtime/execution/tickets/README.md)

## Planning links

- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
