---
ticket_code: T0012
---

# opt.bytecode.predicate-branch-fusion — Predicate + branch fusion

Priority: **P1**  
State: **OPEN**
Depends on: opt.bytecode.bytecode-and-vm-execution, opt.runtime.numeric-int-float-fast-paths comparison kernels, opt.call.selected-call-intrinsic-lowering selected-call lowering, **opt.bytecode.cfg-transform-safety complete CFG/branch-transform safety**, and the **opt.runtime.safepoint-polling-fast-path execution-control batching contract**.  
May compose with: opt.bytecode.runtime-input-quickening input quickening.  
Should begin only after unfused comparison intrinsics are accepted.

The current VM services execution control and the GC/reactor safepoint before every opcode, so physically collapsing predicate + branch is not enabled merely because the pair is semantically pure.

## 1. Objective

Remove transient Telos Bool materialization and the extra consumer dispatch when a canonical intrinsic predicate is consumed immediately by a conditional branch.

Target transformation:

```text
predicate intrinsic
-> push Bool
-> JumpIfFalse / JumpIfTrue
```

becomes a runtime-local execution plan:

```text
guard
-> compare/predicate
-> branch
```

without adding a family of comparison-specific branch bytecodes.

## Implementation checkpoint — 2026-12-07

opt.bytecode.predicate-branch-fusion is now active as a runtime-only overlay over the admitted logical `RuntimeIntrinsic/TryRuntimeIntrinsic + JumpIfFalse` sequence. The portable branch remains present and independently executable; the optimized hit simply advances the live frame IP past it. That distinction allows a separate predecessor to enter the real `JumpIfFalse` safely while still rejecting producer-interior entries and branch-local semantic/provenance metadata that would be physically skipped.

Fusion is materialized only for trusted lanes that are `BRANCH_FUSIBLE` and also explicitly nonallocating, nonraising, nondeclining, and nonreentrant. This defensive conjunction prevents a future lane-catalog edit from widening batching semantics merely by setting the fusion capability bit.

The fused execution path uses a dedicated host-`bool` kernel interface rather than constructing `Value::bool` and decoding it again. Current coverage includes Int relational predicates (including the complete-domain borrowed LargeInt slow lane), Float relational predicates, Float finite/NaN/infinite predicates, `Bool.not`, Char predicates, Option presence predicates, `String.isCharBoundary`, and `String.rawEquals`. When fused with a opt.proof.guaranteed-representation-proofs checked-entry unary predicate, execution runs directly from the checked activation through direct local acquisition, unchecked raw extraction, host `bool`, and branch target selection without reintroducing a carrier check. Ordinary unfused RIF continues to use the canonical Value-returning kernel path.

Structural/source-free evidence now includes:

- true/false fused branches and guarded-miss fallback parity;
- Float NaN, signed-zero, infinity, and subnormal behavior;
- complete-domain LargeInt predicate slow-lane parity;
- host-bool coverage for every currently branch-fusible executor family;
- branch-only fusion and composition with opt.bytecode.runtime-input-quickening direct producer acquisition;
- exact physical-dispatch evidence: branch-only fusion removes one `JumpIfFalse` interpreter-loop iteration;
- active execution-control policy denial through the shared opt.runtime.safepoint-polling-fast-path batching contract;
- source-free package reconstruction with unchanged portable logical bytecode and matching source/artifact counters.

The remaining acceptance item is release-mode performance evidence on tight comparison loops, induction-variable control flow, Float predicates, and representative Ecom/control-heavy workloads. The runtime overlay adds a per-IP plan lookup only in chunks with transform candidates; performance acceptance must demonstrate that saved dispatch/stack traffic dominates that lookup cost.

---

## 2. Normative references

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../BYTECODE-CONTRACT.md](../../plans/optimization/runtime/intrinsics/BYTECODE-CONTRACT.md)
- [../DATA-MODEL.md](../../plans/optimization/runtime/intrinsics/DATA-MODEL.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)
- [../DECISIONS.md](../../plans/optimization/runtime/intrinsics/DECISIONS.md)

---

## 3. First supported producers

Begin with canonical predicates whose result contract is exactly Boolean and whose kernel can expose a host bool without allocation.

Initial set:

```text
Int <
Int <=
Int >
Int >=

Float <
Float <=
Float >
Float >=

Bool.not
simple Float predicates where immediately branched
```

Do not include `NumberCompare` until the consumer is an Ordering-specific branch transformation with its own proof.

---

## 4. Portable bytecode remains unchanged

The portable artifact continues to contain canonical logical instructions, e.g.:

```text
TryRuntimeIntrinsic comparison
JumpIfFalse target
```

or:

```text
RuntimeIntrinsic comparison
JumpIfFalse target
```

Fusion is a materialization/runtime execution-plan optimization.

Do not add:

```text
IntLessJumpFalse
FloatGreaterJumpTrue
BoolNotJumpFalse
...
```

portable opcodes.

---

## 5. Fusion eligibility

A predicate/branch pair may fuse only when all are true:

1. intrinsic operation's trusted contract guarantees one Bool result;
2. branch consumes exactly that result;
3. Bool has no other consumer;
4. instructions are statically adjacent in the same chunk unless existing fusion infrastructure proves a wider pattern;
5. no control-flow edge enters between producer and consumer;
6. no source/debugger mode requires the intermediate Bool as a separately stepped value;
7. no instrumentation mode requires independent physical execution;
8. intrinsic may be executed under the same safepoint/execution-control boundary as the logical pair according to current policy.

If any condition fails, keep unfused execution.

---

## 6. Host-bool kernel interface

Comparison/predicate kernels should expose a canonical host-bool helper where safe.

Examples:

```rust
fn int_less_i64(lhs: i64, rhs: i64) -> bool;
fn float_is_finite(value: f64) -> bool;
```

Unfused RIF uses:

```rust
Value::bool(kernel(...))
```

Fused execution uses the host bool directly to select the branch.

This preserves one canonical predicate semantics.

---

## 7. Fused runtime plan

The resolved execution plan needs enough metadata to identify:

- predicate executor;
- input plan;
- branch polarity;
- branch target/fallthrough;
- guard/miss behavior;
- source/provenance linkage.

Conceptually:

```rust
pub struct ResolvedIntrinsicBranchPlan {
    pub predicate: RuntimeIntrinsicExecutor,
    pub input_plan: RuntimeIntrinsicInputPlan,
    pub branch: IntrinsicBranchKind,
    pub target: usize,
    pub flags: RuntimeIntrinsicExecutionFlags,
}
```

Exact structure may reuse existing superinstruction/runtime-plan machinery.

Do not serialize this structure.

---

## 8. Unconditional predicate fusion

For:

```text
RuntimeIntrinsic(predicate)
JumpIfFalse
```

execution is straightforward:

```text
acquire operands
-> predicate kernel returns bool
-> select branch/fallthrough
```

No Telos Bool is pushed.

The stack after branch decision must equal the logical two-instruction sequence after `JumpIfFalse` consumes its condition.

---

## 9. Guarded predicate fusion

For:

```text
TryRuntimeIntrinsic(predicate, miss -> cold)
JumpIfFalse target
```

the fast hit may fuse predicate + branch.

On representation miss:

- reconstruct/preserve the exact stack expected by the intrinsic's miss target;
- branch to the existing cold generic fallback;
- do not partially execute the logical Bool branch.

The generic fallback eventually rejoins the normal logical control-flow semantics.

This is more complex than unconditional fusion and must be tested independently.

---

## 10. Stack contract

Example logical sequence:

```text
[..., lhs, rhs]
TryRuntimeIntrinsic IntLess
    hit -> [..., bool]
JumpIfFalse target
    -> [...]
```

Fused hit:

```text
[..., lhs, rhs]
-> consume predicate operands
-> branch
-> [...]
```

No transient Bool remains.

The exact operand-pop behavior must match current `JumpIfFalse` semantics.

Inspect live VM branch implementation before coding.

---

## 11. Branch polarity

Support:

```text
JumpIfFalse
JumpIfTrue
```

only if both exist/are semantically equivalent under current bytecode.

Do not implement branch polarity by negating predicate semantics in ways that change NaN/unordered behavior.

For example:

```text
!(a < b)
```

is not necessarily interchangeable with another relation under all numeric semantics.

The fused plan consumes the already-defined predicate result and branch polarity.

---

## 12. Float semantics

Float fusion must preserve exact ordinary predicate behavior around:

- NaN;
- ±0.0;
- infinities;
- subnormals.

Do not substitute total ordering for ordinary relational predicates.

Differential tests must include unordered NaN cases.

---

## 13. Source/debug provenance

Fused execution conceptually represents two logical instructions.

Errors from predicate execution use the predicate/call source span.

Branch tracing/debugger behavior must remain compatible with current source-level stepping policy.

If exact bytecode stepping requires both events, disable fusion in that mode.

Do not rewrite portable source maps.

---

## 14. Safepoint/execution-control policy

Baseline fusion must not silently remove a required execution-control service point.

The live VM currently executes `check_execution_control()` and `service_gc_safepoint()` before each opcode. Physically collapsing predicate + branch therefore changes the number of service boundaries.

opt.bytecode.predicate-branch-fusion must consume the shared opt.runtime.safepoint-polling-fast-path batching/service-cadence contract. It may fuse physically only when that contract says the logical pair can execute without an intervening service point.

At minimum the policy must preserve:

- cancellation;
- deadline/time-slice semantics;
- reactor service;
- GC safepoint legality;
- stepping/profiling modes.

Before opt.runtime.safepoint-polling-fast-path is available, opt.bytecode.predicate-branch-fusion may identify fusion candidates for diagnostics but must leave normal physical dispatch in place.

Do not invent an RIF-specific polling exception.

---

## 15. Interaction with opt.bytecode.runtime-input-quickening

If opt.bytecode.runtime-input-quickening has quickened:

```text
GetLocal i
Constant end
TryRuntimeIntrinsic IntLess
JumpIfFalse
```

opt.bytecode.predicate-branch-fusion may extend the resolved plan to:

```text
read local i
read constant end
guard
compare
branch
```

with no producer pushes and no Bool push.

Composition must remain runtime-local.

Do not add a four-operation portable superinstruction.

---

## 16. Materialization strategy

Prefer extending the repository's existing superinstruction/materialization pass **after opt.bytecode.cfg-transform-safety has replaced the incomplete branch-target inventory with the complete control-flow barrier**.

The pass should:

1. identify admitted intrinsic predicate;
2. verify sole adjacent branch consumer;
3. verify branch-target safety;
4. create fused runtime plan;
5. arrange for logical producer/branch instructions to be skipped physically without corrupting IP-indexed metadata.

Follow existing in-place fusion invariants.

---

## 17. Branch-target safety

Reject fusion if:

- opt.bytecode.cfg-transform-safety reports any independent branch/control-flow entry into the predicate/consumer interior;
- branch target points at the predicate/consumer interior unexpectedly;
- another predecessor targets the branch instruction requiring independent condition stack state;
- exception/provenance flow would differ;
- code relayout would require unsafe offset rewriting.

No control-flow relayout is required for the first implementation.

---

## 18. Counters

Add development counters:

```text
intrinsic_branch_fusion_candidates
intrinsic_branch_fusions
intrinsic_branch_fusion_skipped_debug
intrinsic_branch_fusion_skipped_cfg
```

Operation-level hit counters remain in RIF substrate.

---

## 19. Structural acceptance

For a fused comparison hit:

```text
Telos Bool materialization = 0
JumpIfFalse interpreter execution = 0
predicate result stack push = 0
```

while logical branch outcome remains identical.

If composed with opt.bytecode.runtime-input-quickening, producer dispatches may also be zero.

---

## 20. Tests — Int

For each relation:

- true case;
- false case;
- equal case;
- min/max;
- negative/positive crossing;
- both branch polarities;
- hit/fallthrough targets.

Compare fused vs unfused execution.

---

## 21. Tests — Float

Include:

- NaN lhs;
- NaN rhs;
- +0.0/-0.0;
- infinities;
- equal finite;
- ordered finite;
- subnormal.

Require exact branch parity.

---

## 22. Tests — guarded miss

Force a representation miss at a fused conditional site.

Require:

- no branch decision based on partial predicate;
- exact operand stack reconstructed/preserved for cold fallback;
- generic result Boolean then branch semantics identical to unfused execution.

---

## 23. Tests — CFG rejection

Create cases where:

- branch instruction has an extra predecessor;
- predicate output is duplicated/used elsewhere;
- branch target enters the candidate sequence;
- debugger mode enabled.

Verify no fusion.

---

## 24. Performance gate

Benchmark:

- tight integer comparison loop;
- while-loop induction variable;
- Float predicate loop;
- real Ecom/control-heavy workload.

Report:

- retired physical VM instructions;
- Bool constructions;
- branch-fusion count;
- wall-time delta.

Because no new portable opcode arms are added, layout risk should be lower than opcode-based fusion, but resolved-plan code still needs measurement.

---

## 25. Non-goals

opt.bytecode.predicate-branch-fusion does not:

- fuse arbitrary Boolean expression trees;
- perform general control-flow simplification;
- add JIT code generation;
- infer semantic predicate identity;
- replace language short-circuit lowering;
- fuse Ordering comparisons without a dedicated semantic contract.

---

## 26. Exit criteria

opt.bytecode.predicate-branch-fusion is complete when canonical intrinsic predicates immediately consumed by conditional branches can execute compare/predicate + branch without Telos Bool materialization or an extra branch-opcode dispatch, while preserving miss, NaN, source/debug, opt.bytecode.cfg-transform-safety CFG/independent-entry safety, and the shared opt.runtime.safepoint-polling-fast-path execution-control service contract.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Runtime-only host-bool fusion and structural/source-free evidence are recorded in the implementation checkpoint. The remaining exit gate is matched release timing for comparison, induction, Float and Ecom workloads.

Source anchors: `telos-core/src/vm/runtime_intrinsic.rs::predicate_branch_fusion_host_bool_kernels_cover_fusible_catalog_and_large_int_slow_lane, predicate_branch_fusion_branch_only_and_composed_plans_record_physical_fusion`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
