---
ticket_code: T0014
---

# opt.runtime.intrinsic-micro-runs — Runtime intrinsic micro-runs

Priority: **P2–P3 / deferred**  
State: **PLANNED**
Depends on: stable scalar RIF; opt.bytecode.runtime-input-quickening input quickening; opt.bytecode.predicate-branch-fusion branch fusion; opt.runtime.safepoint-polling-fast-path execution-control/safepoint fast path.

## 1. Objective

Amortize interpreter dispatch over short, already-validated sequences of nonallocating, nonreentrant runtime operations.

This is the final interpreter-level optimization layer in the current RIF architecture.

It is **not**:

- JIT compilation;
- machine-code generation;
- a general trace compiler;
- permission to skip execution-control semantics.

Target example:

```text
read local i
read constant end
IntLess
conditional branch
read local i
read constant 1
IntAdd
store local i
```

may execute as a compact runtime-only micro-run under one outer interpreter dispatch when all legality conditions hold.

---

## 2. Why this is deferred

Baseline RIF already removes:

- method dispatch;
- callable activation;
- scratch machinery;
- argument ABI.

opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion may additionally remove producer and branch dispatches.

Only after those changes are measured can we know whether remaining interpreter dispatch is material enough to justify a micro-run engine.

opt.runtime.safepoint-polling-fast-path must also settle the common execution-control/safepoint service policy, because batching logical bytecodes changes the frequency of returning to the main loop.

---

## 3. Normative references

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../BYTECODE-CONTRACT.md](../../plans/optimization/runtime/intrinsics/BYTECODE-CONTRACT.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)
- [../RISKS.md](../../plans/optimization/runtime/intrinsics/RISKS.md)

---

## 4. Eligibility boundary

A micro-run may contain only **resolved execution lanes** whose trusted lane contracts permit batching.

Do not consult operation identity alone. A semantic operation may have both allocating and nonallocating lanes.

Baseline required **resolved-lane** flags:

```text
may_allocate = false
may_reenter  = false
```

Additionally:

- no operation may require native context;
- no operation may require call environment construction;
- no operation may invoke user code;
- no operation may have a generic miss requiring complex re-entry unless the micro-run has an explicit bailout point with exact state reconstruction;
- no operation may require an independent mandatory safepoint.

Start with unconditional/guaranteed or very high-confidence guarded scalar plans.

---

## 5. Execution-control legality

Before entering a micro-run, check the runtime's shared execution-control state.

A micro-run executes only when:

```text
no GC service is due
AND no reactor service is due
AND no cancellation/deadline service is due
AND exact stepping/tracing does not require per-bytecode execution
```

Exact flags/APIs must come from the post-opt.runtime.safepoint-polling-fast-path runtime.

Do not duplicate polling policy inside RIF.

If service is due, execute canonical bytecodes/plans normally.

---

## 6. Maximum run size

Begin conservatively.

Recommended initial bound:

```text
4–10 logical operations
```

The exact maximum is measured.

Avoid large traces that:

- increase code complexity;
- delay service points;
- require large temporary state;
- create a second interpreter.

The unit is a short basic-block fragment, not an arbitrary loop trace.

---

## 7. Runtime-only representation

Conceptually:

```rust
pub struct RuntimeIntrinsicRun {
    pub ops: SmallVec<[RuntimeMicroOp; N]>,
    pub entry_stack_height: u16,
    pub exit_stack_height: u16,
    pub bailout_points: ...,
}
```

Exact representation should avoid per-execution allocation.

Materialization allocates/builds the plan once.

Do not serialize it.

---

## 8. Micro-op vocabulary

Reuse existing resolved operations rather than inventing new semantic identities.

Potential micro-ops:

```text
LoadLocal
LoadConst
IntrinsicUnary
IntrinsicBinary
CompareBranch
StoreLocal
Pop/stack adjustment when required
```

Keep the vocabulary minimal and directly tied to already-validated portable bytecodes/runtime plans.

Do not implement arbitrary method calls or heap mutation in the first engine.

---

## 9. No portable ABI change

The portable artifact remains:

```text
ordinary bytecodes
+ runtime intrinsic semantic sites
```

The micro-run is reconstructed from validated code after load.

No:

- `IntrinsicRun` portable opcode;
- serialized micro-op block;
- serialized host pointer.

This preserves artifact portability and lets different runtimes choose different batching policies.

---

## 10. Run discovery

Discover only straight-line validated regions.

Initial requirements:

- single basic block;
- no external branch target into the interior;
- no exception handler/edge entering interior;
- known stack height at every point;
- all operations micro-run eligible;
- no source-level control boundary requiring independent execution.

Loops may repeatedly execute a run, but the run itself is one straight-line/basic-block fragment with explicit final branch.

---

## 11. Branch handling

A run may end with one fused conditional branch if opt.bytecode.predicate-branch-fusion has already validated it.

Do not include arbitrary internal control flow in the first implementation.

Preferred shape:

```text
linear micro-ops
-> optional terminal branch
```

This keeps state reconstruction simple.

---

## 12. Guarded intrinsic bailout

If a guarded intrinsic inside the run can miss, the run must have an exact bailout protocol.

At bailout:

- reconstruct the same VM stack/local state as the logical portable stream immediately before the miss target;
- set instruction pointer to the canonical miss target;
- return to main interpreter.

Do not continue executing later micro-ops after miss.

For the first implementation, it is acceptable to restrict micro-runs to no-miss `RuntimeIntrinsic`/guaranteed plans until this bailout machinery is proven.

---

## 13. Errors

A real kernel error immediately exits the run through the ordinary runtime error path.

Preserve:

- source span of the logical operation;
- error payload;
- traceback/call-site attribution.

The run descriptor must retain mapping from micro-op position to logical instruction/source provenance.

---

## 14. Stack/local state

Materialization validates exact entry and exit stack heights.

The run executor may keep temporary `Value`s in host locals/registers, but before:

- bailout;
- error path requiring stack inspection;
- returning to main loop;

it must publish the canonical VM state required by that boundary.

Do not leave hidden register-only Telos values across a GC/service point.

---

## 15. Allocation prohibition first

The first micro-run engine accepts only nonallocating operations.

Reason:

- simplifies GC rooting;
- permits service deferral over short run;
- avoids hidden safepoints;
- reduces bailout complexity.

Allocating runs require a later explicit extension and are not implied by this ticket.

---

## 16. Reentrancy prohibition first

Operations that may call back into Telos/user/native code are excluded.

A micro-run is a closed interpreter-internal computation.

If an operation's descriptor has `may_reenter`, break the run before it.

---

## 17. Debugger/tracing

Exact stepping mode disables micro-runs or expands them logically one operation at a time.

Tracing policy must distinguish:

- logical operations;
- physical run execution.

User-facing debugger semantics follow logical bytecodes/source, not micro-run internals.

Do not expose micro-op indices as source locations.

---

## 18. Profiling counters

Add:

```text
intrinsic_run_candidates
intrinsic_runs_materialized
intrinsic_run_entries
intrinsic_run_ops_executed
intrinsic_run_bailouts
intrinsic_run_disabled_service_due
intrinsic_run_disabled_debug
```

These are development/perf counters.

---

## 19. Benchmark targets

Use loops already improved by opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion:

- integer induction loop;
- comparison + increment;
- Float predicate loop;
- Range stepping once available.

Measure:

- physical interpreter dispatches;
- service checks;
- wall time;
- bailout rate;
- debugger-disabled vs normal release mode.

---

## 20. Acceptance bar

opt.runtime.intrinsic-micro-runs has a high bar because it adds a second runtime execution layer.

Accept only when:

1. post-opt.bytecode.runtime-input-quickening/012 profiling shows dispatch remains a top cost;
2. the micro-run reduces dispatch materially;
3. release timing improves beyond layout/noise;
4. execution-control semantics are unchanged;
5. bailout/error state reconstruction is exact;
6. code complexity remains bounded.

If the remaining dispatch cost is no longer material, leave this ticket unimplemented.

---

## 21. Non-goals

opt.runtime.intrinsic-micro-runs does not implement:

- tracing JIT;
- machine code;
- arbitrary loops/traces;
- allocating/reentrant operations in first version;
- dynamic speculative method resolution;
- mutation batching;
- source-level optimization.

---

## 22. Exit criteria

opt.runtime.intrinsic-micro-runs is complete only if short validated nonallocating/nonreentrant intrinsic regions can execute under one interpreter dispatch when shared execution-control state permits, with exact bailout/error/debug semantics and a measured runtime benefit that justifies the added execution layer.

## Live source reconciliation — 2026-12-21

Lifecycle **PLANNED**. Existing quickening/fusion overlays do not establish general micro-runs. Defer until execution-control and fusion acceptance are complete; preserve bounded safepoint service and portable bytecode.

Source anchors: `telos-core/src/vm/runtime_intrinsic.rs::RuntimeIntrinsicExecutionLaneContract`; `telos-core/src/chunk.rs`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/runtime/intrinsics/IMPLEMENTATION-SEQUENCE.md](../../plans/optimization/runtime/intrinsics/IMPLEMENTATION-SEQUENCE.md)
- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
