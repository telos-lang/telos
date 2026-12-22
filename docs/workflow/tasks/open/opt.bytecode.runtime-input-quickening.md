---
ticket_code: T0011
---

# opt.bytecode.runtime-input-quickening — Runtime input-plan quickening

Priority: **P1**  
State: **IMPLEMENTED / STRUCTURALLY VERIFIED — source-free and service-control parity pass; release performance gate remains open**  
Depends on: opt.bytecode.bytecode-and-vm-execution, opt.artifact.artifact-validation-and-parity, opt.bytecode.scratch-free-hot-lowering/opt.call.selected-call-intrinsic-lowering baseline lowering stability, **opt.bytecode.cfg-transform-safety complete CFG/branch-transform safety**, and the **opt.runtime.safepoint-polling-fast-path execution-control batching contract**.  
Should begin only after baseline RIF structural/performance acceptance.

The opt.runtime.safepoint-polling-fast-path dependency is semantic, not merely a performance preference: the current VM executes `check_execution_control()` and `service_gc_safepoint()` before every opcode. Physically skipping producer opcodes changes those service boundaries unless batching is explicitly legal.

## 1. Objective

Reduce interpreter dispatch and stack traffic around already-authorized runtime intrinsics by materializing operand-source plans at executable load/materialization time.

Target pattern:

```text
GetLocal a
GetLocal b
TryRuntimeIntrinsic #site
```

may execute as one resolved intrinsic plan that reads the two locals directly.

Portable bytecode remains canonical and unchanged.

The optimization is runtime-local quickening, not a new portable instruction family.

## Implementation checkpoint — 2026-12-07

opt.bytecode.runtime-input-quickening is now active as a runtime-only execution overlay after artifact admission/materialization. Site-specific producer coordinates are intentionally kept separate from the interned semantic proof table: two instructions may share the same admitted intrinsic proof while reading different locals/constants, so operand-source state cannot be attached to `ResolvedRuntimeIntrinsic` by proof index alone.

The materialized chunk retains canonical logical bytecode and adds a sparse per-IP plan index for the four initial producer forms: `UnaryLocal`, `BinaryLocalLocal`, `BinaryLocalConst`, and `BinaryConstLocal`. Eligible hits read operands directly and skip producer dispatch/pushes. Guarded misses reconstruct the exact logical producer stack before entering the existing cold fallback. Producer-interior independent entries and IP-indexed semantic/provenance metadata remain conservative barriers.

Physical elision consumes the shared opt.runtime.safepoint-polling-fast-path `VM::intrinsic_batching_allowed()` policy. Active execution control, pending/stress GC, reactor activity, `vm-trace`, or opcode histograms force ordinary logical execution. Quickened kernel errors publish the intrinsic's logical post-fetch IP before execution so traceback/source attribution remains the same as normal dispatch.

Structural/source-free evidence now includes:

- all four producer shapes execute directly;
- hit/miss stack-transfer parity, including guarded fallback reconstruction;
- active execution-control policy denial;
- error attribution to the intrinsic logical IP;
- exact physical-dispatch evidence: binary local/local quickening removes two interpreter-loop iterations;
- source-free M7 Int predicate/Ordering package execution, including complete-domain fast/slow lanes;
- source-free M8 Float intrinsic package execution;
- portable artifacts remain unchanged and reconstruct plans after admission.

The remaining acceptance item is the ticket's release-mode performance gate: local-heavy arithmetic/comparison loops and representative Ecom workloads must show that the saved dispatches outweigh the runtime plan lookup and branch cost. This is a performance acceptance requirement, not an implementation/correctness blocker.

---

## 2. Normative references

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../DATA-MODEL.md](../../plans/optimization/runtime/intrinsics/DATA-MODEL.md)
- [../BYTECODE-CONTRACT.md](../../plans/optimization/runtime/intrinsics/BYTECODE-CONTRACT.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)
- [../DECISIONS.md](../../plans/optimization/runtime/intrinsics/DECISIONS.md)

---

## 3. Runtime input-plan shape

The live `RuntimeIntrinsicInputPlan` retains `Stack` for the shared resolved proof. The separate per-instruction `IntrinsicProducerPlan` carries `UnaryLocal`, `BinaryLocalLocal`, `BinaryLocalConst` or `BinaryConstLocal`. This separation permits two sites with the same proof to use different producer coordinates.

## 4. No portable opcode explosion

Explicitly do not add:

```text
IntAddLocalLocal
IntAddLocalConst
IntMulLocalLocal
IntLessLocalConst
...
```

to `Bytecode` or the artifact ABI.

Operand source is an execution-plan property, not operation identity.

The same input plan can be reused by all eligible intrinsic executors.

---

## 5. Materialization-time pattern recognition

Pattern recognition occurs after portable artifact admission, on validated executable code.

First supported patterns:

### Unary local

```text
GetLocal a
RuntimeIntrinsic/TryRuntimeIntrinsic
```

### Binary local/local

```text
GetLocal a
GetLocal b
RuntimeIntrinsic/TryRuntimeIntrinsic
```

### Binary local/constant

```text
GetLocal a
Constant k
RuntimeIntrinsic/TryRuntimeIntrinsic
```

### Binary constant/local

```text
Constant k
GetLocal b
RuntimeIntrinsic/TryRuntimeIntrinsic
```

Do not add more producer classes until counters justify them.

---

## 6. Adjacency requirement

Baseline quickening only recognizes statically adjacent producer/intrinsic sequences within one chunk/prototype.

Do not chase dataflow across:

- branches;
- loops;
- arbitrary stack manipulation;
- calls;
- labels/merge points;
- exception edges.

This keeps the first implementation mechanical and validator-friendly.

---

## 7. Branch-target safety

A producer instruction cannot be skipped if any control-flow edge targets it independently.

Before quickening:

- use the complete opt.bytecode.cfg-transform-safety branch/control-flow index, not the pre-RIF partial `Chunk::branch_targets()` implementation;
- ensure no branch targets the interior of the candidate sequence;
- ensure no exceptional/provenance edge requires independent execution;
- ensure every IP-indexed side-table/provenance invariant required by opt.bytecode.cfg-transform-safety is preserved.

If uncertain, leave `Stack` plan.

---

## 8. Source-span and provenance safety

Quickening must preserve source/debug attribution.

The runtime may execute the logical sequence as one plan, but:

- intrinsic errors still use the intrinsic/call source span;
- debugger/disassembly can still show original bytecodes;
- tracing mode that expects per-bytecode events may disable quickening.

Do not rewrite portable source maps.

---

## 9. Execution-control and step/debug semantics

The live dispatch loop currently services:

```rust
self.check_execution_control()?;
self.service_gc_safepoint();
```

before every opcode. A quickened local/local hit that physically skips two producer dispatches therefore also removes two ordinary service opportunities.

opt.bytecode.runtime-input-quickening may physically elide those opcodes only after opt.runtime.safepoint-polling-fast-path provides a shared rule/API establishing when a short run of nonallocating/nonreentrant logical operations may execute between service points.

Until that contract exists, an implementation may discover/materialize quickening candidates for diagnostics, but the default runtime must not physically skip the producer dispatches.

If exact bytecode stepping or instrumentation requires each producer to retire independently, use ordinary `Stack` execution even after opt.runtime.safepoint-polling-fast-path.

Quickening policy must be able to decline at runtime/materialization depending on execution-control/debug configuration.

Performance mode must not silently change cancellation/deadline/reactor/GC or debugger semantics.

---

## 10. Counter/profiling semantics

Opcode histogram/per-instruction counters need an explicit policy.

Recommended:

- preserve logical portable instruction counts in diagnostic modes by disabling quickening; or
- expose separate “logical” vs “executed quickened plan” counters.

Do not report a quickened run as if `GetLocal` physically executed when it did not unless the counter is explicitly logical.

---

## 11. Stack-transfer equivalence

A quickened plan must leave the same stack state as the original sequence.

Example:

```text
GetLocal a
GetLocal b
TryRuntimeIntrinsic
```

### Hit

Original:

```text
stack_before
-> push a
-> push b
-> consume both/push result
=> stack_before + result
```

Quickened:

```text
read locals directly
-> execute intrinsic
-> push/publish result exactly once
=> same stack
```

### Miss

This is more delicate.

A `TryRuntimeIntrinsic` miss must preserve the logical fallback operand stack expected by the portable miss target.

Therefore a quickened conditional plan must reconstruct/publish the two logical operands before branching to the miss target, unless the miss target itself is also represented by a compatible quickened cold-fallback plan.

Baseline requirement:

> On miss, materialize the exact stack state the original producer bytecodes would have produced before branching.

Do not sacrifice miss correctness for hit speed.

---

## 12. Conditional quickening hit path

For a guarded intrinsic hit, direct-local plan should avoid:

- two producer interpreter dispatches;
- two stack pushes prior to execution.

Conceptually:

```text
load local a Value
load local b Value
raw representation guard
kernel
push/replace result
```

The exact stack write depends on pre-sequence stack height.

---

## 13. Conditional quickening miss path

On miss:

```text
push logical lhs
push logical rhs
branch to existing miss target
```

This cold reconstruction cost is acceptable when hit rate is high.

Measure guard miss rate before enabling quickening broadly.

---

## 14. Constant handling

`Constant k` quickening reads the validated chunk constant directly.

It must preserve:

- exact `Value`;
- any constant-materialization semantics already completed before runtime;
- source/provenance rules.

Do not quicken an instruction that performs more than a pure constant load.

---

## 15. Local handling

Direct local reads must preserve current VM semantics for:

- stack offset;
- uninitialized binding behavior;
- local slot validation;
- any runtime type retention metadata associated with the load.

If `GetLocal` performs a semantic check beyond a pure indexed load, the quickened plan must reproduce it or remain disabled.

Do not assume `GetLocal` is semantically trivial without inspecting the live VM implementation.

---

## 16. Resolved-site ownership

The quickened producer plan lives in a parallel per-instruction runtime execution-plan table. The shared `ResolvedRuntimeIntrinsic` does not own producer coordinates.

Do not modify cold proof metadata.

Do not serialize the quickened plan.

Different runtimes/build modes may choose different plans for the same artifact.

---

## 17. Interaction with superinstructions

Current Telos already has an in-place superinstruction/fusion mechanism for producer/invoke patterns.

However, the pre-RIF implementation's branch-target inventory is incomplete for all live conditional branches. opt.bytecode.cfg-transform-safety repairs that prerequisite first.

After opt.bytecode.cfg-transform-safety, opt.bytecode.runtime-input-quickening should reuse the existing in-place fusion invariants where practical:

- no control-flow relayout;
- no branch-offset rewrite when avoidable;
- preservation of parallel span/cache tables;
- deterministic materialization.

Do not create a second incompatible quickener if existing infrastructure can be generalized.

---

## 18. Interpreter integration

Avoid adding new main-loop opcode arms.

The intrinsic handler consults its resolved input plan.

Conceptually:

```rust
match producer_plan {
    None => ...,
    BinaryLocalLocal(a, b) => ...,
    ...
}
```

If this match becomes material, factor input acquisition into a compact helper/table, but do not respond by creating portable opcodes.

---

## 19. Verification — structural

For a local/local hot hit, demonstrate:

```text
GetLocal interpreter executions removed = 2
intrinsic execution events             = 1
result identical                       = yes
```

For local/constant:

```text
GetLocal removed = 1
Constant removed = 1
```

Logical portable code remains unchanged.

---

## 20. Verification — miss

For every conditional input plan:

- force representation miss;
- inspect miss-target stack;
- require exact original producer stack state;
- then execute generic cold fallback;
- compare result/error with non-quickened execution.

This is a hard acceptance test.

---

## 21. Verification — branch targets

Create fixtures where:

- branch targets first producer;
- branch targets second producer;
- branch jumps over sequence;
- sequence straddles a merge.

Only safe sequences quicken.

---

## 22. Verification — debugger/instrumentation

When exact stepping/tracing mode is enabled:

- verify quickening is disabled or semantically expanded;
- source spans remain correct;
- no instruction is silently skipped from user-visible stepping.

---

## 23. Performance gate

Measure:

- arithmetic local/local loops;
- comparison local/constant loops;
- real Ecom loops;
- miss-heavy controls.

Report:

- retired interpreter instructions;
- intrinsic hit rate;
- wall-time change;
- code-layout effect (should be minimal because no new opcode arms).

Quickening is accepted only when reduced dispatch translates into measurable or structurally compelling improvement.

---

## 24. Non-goals

opt.bytecode.runtime-input-quickening does not:

- perform general SSA/dataflow optimization;
- eliminate arbitrary stack operations;
- rewrite portable artifacts;
- add JIT compilation;
- fuse branches (opt.bytecode.predicate-branch-fusion);
- execute multi-intrinsic runs (later ticket);
- infer semantic authority.

---

## 25. Exit criteria

opt.bytecode.runtime-input-quickening is complete when validated local/local and local/constant producer sequences execute through resolved input plans with fewer interpreter dispatches, preserve exact miss stack state, require no new portable opcodes, remain optional/runtime-local, use opt.bytecode.cfg-transform-safety's complete independent-entry barrier, and skip main-loop service boundaries only under the shared opt.runtime.safepoint-polling-fast-path legality contract.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/vm/runtime_intrinsic.rs::RuntimeIntrinsicInputPlan and materialize_intrinsic_transform_plans keep producer plans separate from the proof pool. input_quickening_input_quickening_records_physical_execution_and_policy_denial asserts two dispatch iterations saved.

The source and recorded focused evidence cover runtime-local shapes and policy denial. The matched release performance gate in section 23 remains open. The live per-site producer plan is separate from the shared resolved proof. No tests or builds were run for this review.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
