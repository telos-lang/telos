---
ticket_code: T0015
---

# opt.bytecode.cfg-transform-safety — Post-emission CFG and transformation safety substrate

Priority: **P1 correctness prerequisite**  
State: **CLOSED / VERIFIED**  
Depends on: stable baseline bytecode model; opt.bytecode.bytecode-and-vm-execution once `TryRuntimeIntrinsic` exists.  
Blocks physical dispatch-eliding forms of: opt.bytecode.runtime-input-quickening, opt.bytecode.predicate-branch-fusion, opt.runtime.intrinsic-micro-runs.

## 1. Objective

Establish one complete, testable in-memory control-flow inventory that every post-emission optimizer can trust before it skips or fuses logical bytecodes.

The immediate defect is concrete: the current `Chunk::branch_targets()` recognizes only a subset of live branch instructions while `Chunk::fuse_superinstructions()` relies on that set to decide whether an instruction may safely become physically dead.

RIF quickening/fusion must not build on an incomplete inventory.

---

## 2. Current live gap

At the audited branch, `Chunk::branch_targets()` recognizes:

```text
Jump
JumpIfFalse
JumpIfNone
Loop
GuardBool
GuardBlock
```

but live bytecode/portable control flow also includes branch-bearing forms such as:

```text
TryInvokeExact.missing_offset
JumpIfUnsupported
ArmBilateralCandidate.decline_offset
```

and RIF will add:

```text
TryRuntimeIntrinsic.miss_offset
```

The portable instruction manifest already classifies the existing forms as `ConditionalBranch`.

This mismatch creates a real optimizer safety risk: a post-emission transform may regard an instruction as unreachable/interior even though another branch can enter it.

---

## 3. Normative references

- [../BYTECODE-CONTRACT.md](../../plans/optimization/runtime/intrinsics/BYTECODE-CONTRACT.md)
- [../SOURCE-MAP.md](../../plans/optimization/runtime/intrinsics/SOURCE-MAP.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)
- [../DECISIONS.md](../../plans/optimization/runtime/intrinsics/DECISIONS.md)
- [../RISKS.md](../../plans/optimization/runtime/intrinsics/RISKS.md)

---

## 4. Primary owner

Current source:

```text
telos-core/src/chunk.rs
```

Relevant symbols:

```text
Chunk::branch_targets
Chunk::fuse_superinstructions
```

Secondary owners:

```text
telos-core/src/bytecode.rs
telos-compiler-artifact/src/executable/instruction.rs
telos-core/src/artifact/validate.rs
```

---

## 5. Deliverable A — central in-memory relative-branch classifier

Introduce one authoritative helper for the in-memory bytecode control-transfer operand.

Conceptually:

```rust
impl Bytecode {
    pub(crate) fn relative_branch_offset(self) -> Option<i32> {
        match self {
            Bytecode::Jump(offset)
            | Bytecode::JumpIfFalse(offset)
            | Bytecode::JumpIfNone(offset)
            | Bytecode::Loop(offset)
            | Bytecode::GuardBool(offset)
            | Bytecode::GuardBlock(offset)
            | Bytecode::JumpIfUnsupported(offset) => Some(offset),

            Bytecode::TryInvokeExact { missing_offset, .. } => Some(missing_offset),
            Bytecode::ArmBilateralCandidate { decline_offset, .. } => Some(decline_offset),
            Bytecode::TryRuntimeIntrinsic { miss_offset, .. } => Some(miss_offset),

            _ => None,
        }
    }
}
```

Exact location/API may differ.

The invariant is:

> every in-memory instruction with a relative control-transfer target is represented in one exhaustive semantic helper used by post-emission transforms.

Do not maintain a separate partial branch match inside each optimizer.

---

## 6. Deliverable B — control-flow classification

Where useful, add an in-memory control-flow class:

```text
Fallthrough
UnconditionalBranch
ConditionalBranch
FunctionExit
NonLocalExit
ExceptionalTermination
```

or another small representation compatible with the live VM.

This is optional if the branch-offset helper is sufficient for current transforms, but future transformation logic must not infer control flow from opcode names independently.

Do not duplicate the portable manifest mechanically if a smaller in-memory API suffices.

---

## 7. Deliverable C — complete branch-target set

Rewrite `Chunk::branch_targets()` to consume the central helper.

Requirements:

- target formula matches VM relative-offset semantics:
  `instruction_index + 1 + offset`;
- negative/out-of-range targets are ignored/rejected consistently with the caller's validation context;
- all conditional/unconditional relative branches contribute targets;
- function exits/exceptional termination do not create targets.

Once opt.bytecode.bytecode-and-vm-execution lands, `TryRuntimeIntrinsic` must be included automatically through the helper.

---

## 8. Deliverable D — transformation barrier API

Post-emission optimizers should query a conservative barrier rather than manually reconstruct CFG rules.

Conceptually:

```rust
pub(crate) struct ChunkControlFlowIndex {
    branch_targets: HashSet<usize>,
}

impl ChunkControlFlowIndex {
    pub fn is_independent_entry(&self, ip: usize) -> bool;
}
```

A full object is optional; a complete target set is sufficient if all transform owners use it.

The important contract:

> an instruction with any independent branch predecessor cannot be physically skipped/fused as an interior instruction unless the transform explicitly preserves that entry semantics.

---

## 9. Deliverable E — migrate existing superinstruction fusion

`Chunk::fuse_superinstructions()` currently uses `branch_targets()`.

After centralization:

- it inherits the complete inventory;
- its existing no-relayout behavior remains;
- `GetLocal|Constant -> Invoke` fusion is blocked when the second instruction is targeted by **any** current branch form.

Add regression tests using `TryInvokeExact`, `JumpIfUnsupported`, or `ArmBilateralCandidate` targeting a potential fusion interior.

This repairs an existing latent optimizer gap independent of RIF.

---

## 10. Deliverable F — portable/in-memory consistency tests

The portable instruction manifest is already a central control-flow description.

Add tests that make drift difficult.

Preferred strategy:

1. construct representative instances of every in-memory relative branch opcode;
2. convert/correlate them with portable instructions where conversion exists;
3. assert in-memory branch classification agrees with portable `ControlFlowKindV1`;
4. explicitly include any in-memory-only instruction forms.

The test does not need to derive one enum from the other, but adding a new branch instruction should make at least one exhaustive/manifest test fail until both control-flow systems are updated.

---

## 11. Deliverable G — side-table/provenance safety checklist

A post-emission transform that physically skips an instruction must account for all IP-indexed metadata owned by `Chunk`.

Current examples include:

- source spans;
- case provenance anchors;
- resolved send/call side tables;
- caches or other instruction-indexed semantic rows.

opt.bytecode.cfg-transform-safety does not need to redesign every side table.

It must provide/document the invariant used by opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion:

```text
no relayout
+ dead instruction remains at original IP
+ metadata either remains logically attached or is explicitly moved to the fused head
```

Use the existing checked-call provenance migration in `fuse_superinstructions()` as precedent.

---

## 12. Deliverable H — no control-flow relayout

The first implementation preserves instruction indices.

Do not:

- delete bytecodes;
- compact code;
- recompute all branch offsets;
- rewrite source maps globally.

opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion may mark/plan instructions as physically skipped while leaving the canonical portable sequence intact.

A general CFG relayout optimizer is outside scope.

---

## 13. Tests — complete current branch inventory

Add direct tests for targets from:

```text
Jump
JumpIfFalse
JumpIfNone
Loop
GuardBool
GuardBlock
TryInvokeExact
JumpIfUnsupported
ArmBilateralCandidate
TryRuntimeIntrinsic
```

plus any additional relative branch instruction present on implementation-time HEAD.

The test table must be refreshed from the live bytecode enum during implementation.

---

## 14. Tests — fusion safety

Construct:

```text
GetLocal
Invoke
```

where the `Invoke` is independently targeted by each applicable branch family.

Require no fusion.

Likewise add the corresponding opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion interior-target tests once those transforms land.

---

## 15. Tests — target formula

Verify forward and backward relative offsets use the same advanced-IP formula as the VM/artifact validator.

Include:

- zero offset;
- positive forward;
- negative backward;
- boundary targets.

---

## 16. Non-goals

opt.bytecode.cfg-transform-safety does not:

- build SSA;
- create a general optimizer CFG;
- delete dead code;
- relayout instructions;
- change runtime branch semantics;
- add new RIF operations;
- decide execution-control batching legality.

opt.runtime.safepoint-polling-fast-path owns the latter.

---

## 17. Exit criteria

opt.bytecode.cfg-transform-safety is complete when:

1. there is one complete in-memory relative-branch inventory;
2. existing superinstruction fusion consumes it;
3. adding/forgetting a branch form is caught by tests;
4. post-emission transforms have a conservative independent-entry barrier;
5. opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion can rely on the substrate without risking hidden control-flow entry into skipped instructions.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
