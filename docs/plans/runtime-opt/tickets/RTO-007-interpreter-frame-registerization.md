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


## Current source context

`run_until_inner` already contains the key first-generation optimization: the active `Rc<Callable>` is hoisted and refreshed by a one-compare guard rather than re-derived from the heap every instruction.

That means RTO-007 must preserve this design and target only the remaining canonical-frame traffic.

Before changing code, identify the exact loop fragment that:

- reads the top frame;
- reads/updates `ip`;
- reads `stack_offset`;
- detects closure/frame change;
- refreshes the hoisted callable.

Record generated assembly or profiler samples for the release build if practical. The historical perf log is useful context, not proof of current cost.

## Frame identity options

### Frame generation token

If `CallFrame` already carries a monotonic generation/token, this is ideal. The local hot state can compare generation before reusing IP/callable.

### Frame depth + generation

Depth alone is unsafe because a frame can return and another activation occupy the same depth. Pair with a generation.

### Address identity

Avoid. `Vec<CallFrame>` can reallocate, and Rust references/pointers across mutable VM operations are difficult to keep sound.

The implementation should prefer a stable logical identity already used for non-local return/home-frame semantics if its lifecycle matches activation identity.

## Canonical frame observability audit

Search every reader of:

- `frame.ip`;
- top-frame closure;
- stack offset;
- source span derived from current IP.

Classify each as:

1. interpreter-internal and can use local hot state;
2. slow-path diagnostic at safepoint/error;
3. asynchronous observer;
4. control-transfer code requiring exact canonical state.

This audit determines writeback frequency.

If traceback creation can happen immediately from an opcode error without first synchronizing, the opcode/error path must store local IP before propagating.

## Transition table requirement

The implementation PR/documentation should include a table like:

| Transition | Store old hot IP? | Load new frame? | Callable refresh? |
|---|---:|---:|---:|
| ordinary same-frame opcode | no | no | no |
| jump | local only | no | no |
| source call push | yes | yes | yes |
| return | yes/remove | yes caller | yes |
| native reentry | yes | on resume | maybe |
| exception unwind | yes | yes | yes |
| non-local return | yes | yes | yes |
| fiber switch | yes | yes | yes |
| slow safepoint service | yes if observer needs it | no unless switch | no |

Do not implement until the actual transition set is complete.

## Hot/cold frame split decision

Measure `size_of::<CallFrame>()` on the current branch and list every field.

Then estimate cache-line footprint for the active frame.

A split is worth considering only if:

- frame is large enough to span multiple cache lines;
- cold fields are touched rarely;
- frame push/pop copies/initialization are measurable.

A split can increase pointer chasing and allocations. It is not automatically faster.

## Interaction with recursive and same-closure frames

A closure-id guard is insufficient:

```text
frame A: closure C, ip 20
call recursively
frame B: closure C, ip 0
```

Any hot-state reuse keyed only by C will execute the wrong instruction stream position.

This case should be a dedicated unit/integration test.

## Interaction with fibers

Fiber suspension must serialize the hot IP into the canonical parked frame before another fiber becomes active.

On resume, hot state is rebuilt from that fiber's top frame.

Test two fibers alternating inside the same callable to catch accidental closure-keyed reuse.

## Error/source-span correctness

A local IP often points to the *next* instruction after fetch. Existing code uses conventions such as `ip.saturating_sub(1)` for source range.

Preserve exact semantics when moving IP local. A one-instruction source-span drift is a correctness bug for diagnostics and semantic-site lookup.

Add tests that assert source ranges/error locations around:

- failing send;
- divide by zero;
- explicit raise;
- non-local return misuse.

## Performance evidence

Measure three levels:

1. no-call tight loop — maximum interpreter-loop sensitivity;
2. fiscal — realistic arithmetic/call workload;
3. pricing — ensures frame changes/calls do not regress.

Also record frame transition counts. A speedup with increased transition bookkeeping should be explainable.

## Stop condition refinement

If generated release code already keeps top-frame fields in registers due to LLVM optimization despite source-level loads, source refactoring may not help. Assembly/profiler evidence should be allowed to close RTO-007 as "compiler already performs effective registerization."
