---
ticket_code: T0002
---

# opt.bytecode.bytecode-and-vm-execution — Executable proof, bytecode, and VM execution substrate

Priority: **P0**  
State: **CLOSED / VERIFIED**  
Depends on: opt.proof.runtime-intrinsic-identity-and-proof.  
Blocks: opt.runtime.numeric-int-float-fast-paths, opt.bytecode.scratch-free-hot-lowering, opt.bytecode.runtime-input-quickening, opt.bytecode.predicate-branch-fusion, opt.runtime.complete-domain-largeint-lanes.  
Artifact completion: opt.artifact.artifact-validation-and-parity.

**Landing/buildability constraint:** the live artifact pipeline exhaustively matches both `Bytecode` and `ExecutableSemanticPool`. The RIF bytecode/pool-surface portion of this ticket must therefore land atomically with the corresponding opt.artifact.artifact-validation-and-parity conversion/admission updates, unless the same commit adds an explicit fail-closed temporary artifact conversion. Pre-bytecode executor/kernel helpers may land earlier.

## 1. Objective

Create the executable/runtime substrate that turns one admitted runtime-intrinsic proof into one compact VM execution event.

This ticket must establish the hot-path invariant before compiler integration:

> A successful scalar intrinsic executes directly over VM values with no selector/method lookup, no callable activation, no argument ABI construction, and no generic dispatch.

opt.bytecode.bytecode-and-vm-execution does **not** own bilateral compiler lowering. opt.bytecode.scratch-free-hot-lowering moves the intrinsic before scratch preservation.

---

## 2. Normative references

Conform to:

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../DATA-MODEL.md](../../plans/optimization/runtime/intrinsics/DATA-MODEL.md)
- [../BYTECODE-CONTRACT.md](../../plans/optimization/runtime/intrinsics/BYTECODE-CONTRACT.md)
- [../KERNEL-FACTORIZATION.md](../../plans/optimization/runtime/intrinsics/KERNEL-FACTORIZATION.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)

---

## 3. Deliverable A — executable cold proof

Add the executable semantic proof type, conceptually:

```rust
pub struct ExecutableRuntimeIntrinsicProof {
    pub operation: RuntimeIntrinsicOperation,
    pub callable: CallableId,

    pub representation: RuntimeRepresentationProof,
    pub authority: RuntimeIntrinsicAuthority,
    pub coverage: RuntimeIntrinsicCoverage,

    pub native_key: Option<PrimitiveKey>,
    pub orientation: Option<BilateralOrientation>,

    // source/provenance only if not already owned by chunk/instruction tables.
}
```

Add the corresponding vector to `ExecutableSemanticPool`.

The exact field/type names may follow current chunk conventions, but the semantic proof must remain separate from the hot runtime executor table.

Add checked add/get APIs with `u16` index bounds if consistent with existing semantic-pool indices.

---

## 4. Deliverable B — compact resolved runtime site

Materialize each executable proof into:

```rust
pub struct ResolvedRuntimeIntrinsic {
    pub executor: RuntimeIntrinsicExecutor,
    pub input_plan: RuntimeIntrinsicInputPlan,
    pub flags: RuntimeIntrinsicExecutionFlags,
}
```

Baseline:

```text
input_plan = Stack
```

The resolved site must not contain:

- selector strings;
- `CallableId`;
- `PrimitiveKey`;
- source strings;
- wrapper digests;
- native anchors;
- world generation;
- VM object handles.

Those remain cold proof/admission data.

---

## 5. Deliverable C — executor identity

Add a compact executor enum with the forcing operation first:

```rust
pub enum RuntimeIntrinsicExecutor {
    IntMulI64,
    // add later as catalog expands
}
```

Subsequent tickets append:

- Int add/sub;
- comparisons;
- Float lanes;
- immediate value lanes;
- structural reads.

Materialization resolves operation + shape once.

The hot executor must not repeatedly do:

```text
switch operation
  -> switch shape
```

if the pair can already resolve to one executor identity.

---

## 6. Deliverable D — derived execution flags

Derive runtime flags from the trusted **exact execution-lane contract** selected by:

```text
exact RuntimeIntrinsicBinding
+ validated representation shape
+ validated coverage
```

Operand/result counts come separately from the operation structural descriptor.

Conceptual flags include:

- guarded;
- complete-domain;
- may allocate;
- may raise;
- may decline;
- may reenter;
- branch-fusible;
- input-quickenable;
- micro-run eligible.

Do not copy arbitrary flags from a portable artifact.

A lane contract is required rather than an operation-wide contract. Example:

```text
NumberMul / ImmediateIntImmediateInt
    may_allocate = true

NumberMul / FloatFloat
    may_allocate = false
```

The resolved flags must reflect the actual materialized lane.

---

## 7. Deliverable E — bytecodes

Add exactly:

```rust
TryRuntimeIntrinsic {
    site: u16,
    operands: u8,
    miss_offset: i32,
}

RuntimeIntrinsic {
    site: u16,
    operands: u8,
}
```

Update together:

- `Bytecode`;
- `BYTECODE_NAMES`;
- `Bytecode::VARIANTS`;
- `Bytecode::index()`;
- opcode histogram arrays;
- disassembler;
- exhaustive VM matches.

Preserve:

```rust
const _: () = assert!(std::mem::size_of::<Bytecode>() == 8);
```

If the direct field layout violates the 8-byte budget, compact the encoding; do not enlarge `Bytecode`.

Portable tags/ABI are completed in opt.artifact.artifact-validation-and-parity.

### Buildability seam

Adding either new `Bytecode` variants or new exhaustive `ExecutableSemanticPool` fields immediately makes current artifact conversion/destructuring incomplete. Do not merge a source-only intermediate that leaves executable capture unable to represent/reject the new forms correctly.

Recommended landing:

```text
preparatory executor/kernel helpers
    -> independently buildable

Bytecode + executable proof/pool surface
+ portable instruction/semantic rows
+ capture/admission/materialization
    -> one atomic buildable change spanning opt.bytecode.bytecode-and-vm-execution + opt.artifact.artifact-validation-and-parity
```

---

## 8. Deliverable F — stack-transfer contract

Implement in-memory validator support.

### `TryRuntimeIntrinsic`

Hit/fallthrough:

```text
pop operands
push 1
```

Miss/taken:

```text
pop 0
push 0
```

### `RuntimeIntrinsic`

```text
pop operands
push 1
```

`operands` must equal the trusted operation structural descriptor.

Malformed direct VM construction returns an internal/validation error rather than unchecked indexing.

---

## 9. Deliverable G — out-of-line interpreter helpers

Keep the central dispatch arms microscopic:

```rust
Bytecode::TryRuntimeIntrinsic { site, operands, miss_offset } => {
    self.execute_try_runtime_intrinsic(site, operands, miss_offset)?;
}

Bytecode::RuntimeIntrinsic { site, operands } => {
    self.execute_runtime_intrinsic(site, operands)?;
}
```

Place executor dispatch and cold/error logic in a focused module/helper rather than inline in `run_until_inner`.

Do not add operation-specific interpreter arms.

---

## 10. Deliverable H — stack-resident execution ABI

For binary stack input:

```rust
let len = self.stack.len();
let lhs = self.stack[len - 2];
let rhs = self.stack[len - 1];
```

On hit:

```rust
self.stack[len - 2] = result;
self.stack.truncate(len - 1);
```

On miss:

```text
stack unchanged
branch to miss target
```

Do not construct:

- `InvocationLayout`;
- `ArgumentView`;
- native `[Value; 8]` staging;
- temporary `Vec<Value>`;
- source/native call frame.

---

## 11. Deliverable I — minimum raw representation guard

For:

```text
Guarded(ImmediateIntImmediateInt)
```

implement a dedicated raw representation helper that validates the current `Value` tag/wrapper metadata.

Target common path:

```text
metadata extraction/mask
metadata extraction/mask
one common miss branch
```

The helper must not call `Value::class()`.

Prefer one combined pair branch over two independently unpredictable branches when generated code permits.

Source-level implementation must be verified through release assembly/IR inspection.

---

## 12. Deliverable J — guaranteed execution

For:

```text
RuntimeRepresentationProof::Guaranteed {
    shape,
    basis: RuntimeRepresentationGuaranteeBasis::CanonicalDomain,
}
```

`RuntimeIntrinsic` executes without a normal representation eligibility branch.

The VM does not decide whether the guarantee is trustworthy; opt.artifact.artifact-validation-and-parity formal admission validates the guarantee basis before the site is materialized. The first accepted basis is `CanonicalDomain`.

A direct hand-built mismatch in debug/test mode may assert/fail internally.

It must not silently fall back to generic dispatch.

---

## 13. Deliverable K — forcing `IntMulI64` executor

opt.runtime.numeric-int-float-fast-paths factors the canonical kernel; opt.bytecode.bytecode-and-vm-execution wires the executor to it.

Execution:

```text
extract raw i64 lhs/rhs
-> canonical int_mul_i64_kernel
-> publish Value result
```

If checked multiplication overflows:

- remain inside intrinsic execution;
- call canonical promotion;
- return `Hit(result)` or a real runtime error;
- do not return `Miss`.

---

## 14. Deliverable L — genuine miss semantics

Internal executor result:

```rust
pub enum RuntimeIntrinsicOutcome {
    Hit(Value),
    Miss,
}
```

`Miss` means only:

> this admitted intrinsic site does not cover the current runtime case and the ordinary path must execute.

For a `FastShapeOnly` immediate Int site, LargeInt/non-raw representation can produce `Miss`.

For complete-domain sites, shape mismatch that selects a known semantic slow lane is not a miss.

---

## 15. Deliverable M — real errors propagate

A canonical kernel error does not trigger fallback.

Examples:

- integer bit/resource limit;
- allocation failure;
- canonical bounds/conversion error in later operations.

Use existing runtime error channels.

Attach original instruction/call source provenance.

---

## 16. Deliverable N — no native activation

The successful forcing hit must execute zero:

- `check_native_activation`;
- `NativeMethodContext`;
- native context stack push/pop;
- native activation depth change;
- native argument staging;
- `NativeDecline` normalization machinery.

RIF enters below the native activation ABI.

---

## 17. Deliverable O — development counters

Add low-cost feature-gated counters sufficient for the forcing path:

```text
intrinsic_attempts[NumberMul]
intrinsic_fast_hits[NumberMul]
intrinsic_representation_misses[NumberMul]
intrinsic_generic_fallbacks[NumberMul]
intrinsic_overflow_promotions[NumberMul]
intrinsic_allocations[NumberMul]
```

Do not create `miss_authority` as a hot runtime concept for exact-callable sites: semantic/artifact authority has already been validated.

Counters are diagnostic only.

---

## 18. Deliverable P — disassembly

Render site metadata descriptively:

```text
TryRuntimeIntrinsic(
  site=N,
  op=NumberMul,
  representation=Guarded(ImmediateIntImmediateInt),
  coverage=FastShapeOnly,
  operands=2,
  miss=...
)
```

Disassembly may consult cold proof metadata.

Runtime execution must not.

---

## 19. Tests — VM stack semantics

Direct VM/chunk tests:

### Hit

```text
before: [..., 6, 7]
after:  [..., 42]
```

### Miss

Use a non-immediate/non-covered value:

```text
before: [..., lhs, rhs]
at miss target: identical [..., lhs, rhs]
```

No stack mutation before miss.

---

## 20. Tests — semantic slow/error behavior

Test:

- multiplication fits immediate -> zero allocation;
- multiplication overflows -> intrinsic hit + promoted result;
- numeric limit violation -> real error, no fallback;
- Some(Int) metadata is not raw Int;
- existential carrier misses baseline lane;
- malformed site index is rejected;
- operand count mismatch is rejected.

---

## 21. Structural hit assertions

Instrument/assert a successful forcing hit performs zero:

```text
Value::class
selector decode/intern
inline-cache probe
method/hierarchy lookup
MethodObject lookup
CallFrame push
native activation
NativeMethodContext
InvocationLayout
ArgumentView
argument Vec
type/conformance environment materialization
```

Scratch/candidate zero-count is owned by opt.bytecode.scratch-free-hot-lowering because compiler lowering has not yet moved the site before scratch.

---

## 22. Code-layout verification

Because new interpreter arms can perturb unrelated benchmark layout:

1. keep both arms tiny;
2. keep operation dispatch out of `run_until_inner`;
3. compare a layout-controlled baseline once the opcodes are present;
4. record whether mere arm presence affects unrelated microbenchmarks.

Do not expand opcode count further to fix a layout issue.

---

## 23. Non-goals

opt.bytecode.bytecode-and-vm-execution does not:

- add deferred cold blocks;
- modify bilateral compiler lowering;
- add generic selected-call lowering;
- add producer quickening;
- add predicate/branch fusion;
- add LargeInt complete-domain lanes;
- add source wrapper certificates;
- independently land unsupported executable bytecode/pool surfaces ahead of opt.artifact.artifact-validation-and-parity;
- add portable schema policy beyond the atomic opt.artifact.artifact-validation-and-parity integration required for those surfaces.

Those are separate tickets.

---

## 24. Exit criteria

opt.bytecode.bytecode-and-vm-execution is complete when a hand-constructed/probed executable chunk can:

1. execute `NumberMul` immediate × immediate through one intrinsic VM dispatch;
2. preserve the stack exactly on a representation miss;
3. promote overflow without generic dispatch;
4. propagate canonical errors;
5. execute without selector/method/native activation;
6. preserve the 8-byte `Bytecode` invariant;
7. expose a compact resolved runtime executor rather than inspecting cold semantic proof on every hit.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
