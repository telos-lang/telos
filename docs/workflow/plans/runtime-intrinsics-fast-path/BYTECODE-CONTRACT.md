# Runtime intrinsic bytecode contract

Status: **RATIFIED IMPLEMENTATION SPECIFICATION**

This document specifies the portable/in-memory instruction contract for runtime intrinsics. It defines control flow, stack transfer, miss semantics, validation obligations, interpreter integration, and compatibility requirements.

The bytecode contract deliberately exposes only generic intrinsic-site execution. Operation-specific specialization remains in materialized runtime metadata.

---

## 1. Current branch baseline

At `feat/const-data` HEAD used for this specification:

```text
Bytecode::VARIANTS             = 156
in-memory dense indices        = 0..155
highest portable opcode tag    = 156
portable bytecode ABI          = V18
size_of::<Bytecode>()          = 8 bytes
latest executable schema       = V36
```

The next portable instruction tags are therefore expected to be 157 and 158, and the next portable bytecode ABI is expected to be V19.

These values are **landing-time reservations, not timeless constants**. Before implementation commits, re-read the live enum/manifest/constants. If concurrent work consumed them, append the next free tags/ABI. Historical tags must never be renumbered.

The 8-byte `Bytecode` size invariant is normative and must remain compile-time asserted.

---

## 2. Portable instruction surface

Use exactly two generic intrinsic instructions:

```rust
Bytecode::TryRuntimeIntrinsic {
    site: u16,
    operands: u8,
    miss_offset: i32,
}

Bytecode::RuntimeIntrinsic {
    site: u16,
    operands: u8,
}
```

The instruction does not encode:

- `RuntimeIntrinsicOperation`;
- representation shape;
- callable identity;
- selector;
- native key;
- executor variant;
- operand source plan.

Those belong to the referenced intrinsic site and its materialized runtime projection.

The explicit `operands` byte exists for structural stack validation without requiring semantic materialization. Admission must prove it equals the trusted operation structural descriptor.

---

## 3. Why two instructions

### `TryRuntimeIntrinsic`

Use when runtime execution may need a genuine fallback edge.

Typical causes:

- `RuntimeRepresentationProof::Guarded` with `FastShapeOnly` coverage;
- a supported guardable carrier may not match the site's physical lane;
- an explicitly partial intrinsic contract allows a semantically legal decline to the ordinary path.

The guard and kernel execute inside one interpreter dispatch.

### `RuntimeIntrinsic`

Use only when there is no normal miss edge.

Typical causes:

- representation is `Guaranteed`;
- the operation's runtime contract covers the complete domain represented at the site;
- lowering/admission proves all required eligibility.

A representation mismatch for an unconditional site is an internal invariant failure, not a generic dispatch opportunity.

---

## 4. `TryRuntimeIntrinsic` input state

Before execution:

```text
[..., operand_0, ..., operand_(n-1)]
```

where:

```text
n == instruction.operands
n == trusted execution contract operand count
```

The operands are already evaluated according to normal Telos evaluation order.

No operand is re-evaluated by the intrinsic.

---

## 5. `TryRuntimeIntrinsic` hit edge

On a fast/semantic-domain hit:

1. obtain the compact resolved intrinsic site;
2. obtain the operand window according to the baseline stack input plan;
3. perform only the representation test required by a guarded site;
4. if the immediate representation lane does not match but coverage is `CompleteSemanticDomain`, execute the intrinsic semantic slow lane rather than taking the generic miss edge;
5. execute the canonical shared kernel;
6. consume exactly `operands`;
7. publish exactly one result value;
8. fall through to the next bytecode.

Stack transfer:

```text
pop operands
push 1
```

No success jump is part of the instruction.

The common successful path is fallthrough.

---

## 6. `TryRuntimeIntrinsic` genuine miss edge

A miss means:

> The validated intrinsic site does not cover this runtime case and ordinary Telos execution must resume.

On miss:

- no canonical kernel side effect has occurred;
- no operand has been consumed;
- no result has been published;
- the logical operand stack is fallback-compatible;
- instruction pointer transfers by `miss_offset`.

Stack transfer:

```text
pop 0
push 0
```

A representation mismatch is a generic miss **only** for a site whose coverage is `FastShapeOnly`.

For `CompleteSemanticDomain`, representation mismatch selects an intrinsic slow lane whenever that domain lane exists.

---

## 7. Errors are not misses

A canonical semantic error is a real Telos runtime error.

Examples:

- integer resource/bit limit;
- division-by-zero for an operation whose canonical semantics raise;
- bounds error where the canonical operation raises;
- conversion failure;
- allocation/resource failure;
- any canonical kernel error.

The VM must propagate the error with ordinary source/call-site provenance.

It must not branch to generic fallback after a kernel error.

Fallback is for unsupported runtime cases, not for retrying failed semantics.

---

## 8. Overflow is not a miss

For immediate Int arithmetic:

```text
checked machine add/sub/mul
  overflow
    -> canonical integer promotion
```

The overflow path remains inside intrinsic execution.

It may allocate a LargeInt result.

It must not take `miss_offset` merely because the i64 result overflowed.

---

## 9. `RuntimeIntrinsic` semantics

Input:

```text
[..., operand_0, ..., operand_(n-1)]
```

Execution:

1. resolve the already-materialized compact site;
2. acquire operands;
3. execute without an eligibility miss branch;
4. run any canonical semantic slow path that is part of the operation;
5. consume exactly `operands`;
6. push exactly one result;
7. fall through.

Stack transfer:

```text
pop operands
push 1
```

The instruction may still raise a canonical runtime error.

It simply cannot normally decline to generic dispatch.

---

## 10. Representation-guard contract

A guarded scalar intrinsic checks physical representation only.

Examples:

```text
ImmediateIntImmediateInt:
    lhs raw immediate Int?
    rhs raw immediate Int?

FloatFloat:
    lhs raw Float?
    rhs raw Float?

Bool:
    receiver raw Bool?
```

The guard must not perform:

- `Value::class()` for ordinary scalar lanes;
- class hierarchy lookup;
- selector decode/interning;
- inline-cache lookup;
- method lookup;
- `MethodObject` lookup;
- callable identity lookup;
- world-generation lookup.

Those are not bytecode-level eligibility checks.

---

## 11. Structural stack validation

Artifact validation uses edge-specific transfer.

Conceptually:

```rust
I::TryRuntimeIntrinsic { operands, .. } => {
    let operands = usize::from(operands);
    require_stack_values(..., operands)?;

    Ok(StackTransfer::Conditional {
        taken: StackDelta {
            pop: 0,
            push: 0,
        },
        fallthrough: StackDelta {
            pop: operands,
            push: 1,
        },
    })
}

I::RuntimeIntrinsic { operands, .. } => {
    let operands = usize::from(operands);
    require_stack_values(..., operands)?;
    Ok(linear(operands, 1))
}
```

For `TryRuntimeIntrinsic`:

- taken edge = miss branch;
- fallthrough edge = intrinsic result.

The site validator separately proves `operands` equals the trusted operation descriptor.

---

## 12. Branch encoding

`TryRuntimeIntrinsic` is a conditional branch instruction.

`miss_offset` is interpreted using the repository's existing relative-branch convention from the instruction pointer state used by other conditional branches.

Do not invent a second offset convention.

The implementation must update all central branch helpers so the new instruction participates in:

- control-flow classification;
- relative offset extraction;
- branch target calculation;
- branch target structural validation;
- CFG traversal;
- provenance traversal;
- disassembly;
- any branch-rewrite/patch helper.

Manual offset arithmetic in compiler call sites is prohibited when an existing patch helper can be extended.

---

## 13. Hot/cold CFG layout

Normative layout:

```text
... operands produced ...
TryRuntimeIntrinsic miss -> cold_fallback

hot continuation:
    ...

cold_fallback:
    ... existing selected/generic semantics ...
    -> rejoin hot continuation as required
```

The hit path falls through.

The compiler must not emit:

```text
TryRuntimeIntrinsic
Jump success
...
```

as the default layout.

Cold-block placement may require a later jump back to the continuation, but the common intrinsic hit must not pay an unconditional success jump.

---

## 14. In-memory enum integration

When the two variants land, update together:

- `Bytecode`;
- `BYTECODE_NAMES`;
- `Bytecode::VARIANTS`;
- `Bytecode::index()`;
- opcode histogram bookkeeping;
- disassembler;
- VM exhaustive matches;
- validators;
- artifact conversion;
- any instruction-classification utilities.

Append dense indices; do not alter historical index meaning.

After adding two variants, if no concurrent opcodes land first, the expected in-memory count is:

```text
Bytecode::VARIANTS = 158
```

and the two new dense indices are expected to be 156 and 157.

This dense index space is distinct from the portable wire tag space.

---

## 15. 8-byte bytecode budget

The implementation must preserve:

```rust
const _: () = assert!(std::mem::size_of::<Bytecode>() == 8);
```

The proposed conditional fields:

```text
site: u16
operands: u8
miss_offset: i32
```

must be validated against the live enum layout.

If Rust enum layout causes the variant to exceed the 8-byte budget, use a compact packed operand or auxiliary-site encoding rather than increasing `Bytecode` size.

Increasing `Bytecode` size is outside RIF scope and is not an acceptable incidental consequence.

---

## 16. Portable instruction tags

If the current branch state remains unchanged at landing:

```text
157 => TryRuntimeIntrinsic
158 => RuntimeIntrinsic
```

and:

```text
PORTABLE_BYTECODE_ABI_V19
```

Recommended manifest shape:

```rust
157 => TryRuntimeIntrinsic => ConditionalBranch {
    site: u16 => RuntimeIntrinsicSite,
    operands: u8 => Count,
    miss_offset: i32 => RelativeJump
},

158 => RuntimeIntrinsic => Fallthrough {
    site: u16 => RuntimeIntrinsicSite,
    operands: u8 => Count
},
```

The exact macro syntax must follow the live artifact instruction manifest.

---

## 17. Operand domain

Add a typed portable operand domain:

```text
RuntimeIntrinsicSite
```

for `site`.

It refers to the portable semantic pool's runtime-intrinsic vector.

Admission validates:

```text
site < runtime_intrinsics.len()
```

and then validates the referenced row semantically.

---

## 18. Portable control-flow classification

The portable manifest must classify:

```text
TryRuntimeIntrinsic -> ConditionalBranch
RuntimeIntrinsic    -> Fallthrough
```

Any manifest self-test that enumerates known conditional tags must be updated.

This is required so generic validation does not accidentally treat `TryRuntimeIntrinsic` as linear.

---

## 19. Interpreter handler shape

The main interpreter loop remains small.

Conceptually:

```rust
Bytecode::TryRuntimeIntrinsic { site, operands, miss_offset } => {
    self.execute_try_runtime_intrinsic(site, operands, miss_offset)?;
}

Bytecode::RuntimeIntrinsic { site, operands } => {
    self.execute_runtime_intrinsic(site, operands)?;
}
```

Do not inline the full operation/shape match into the central loop.

The helper resolves directly to the compact materialized site.

---

## 20. Successful-hit forbidden work

The ordinary successful scalar path performs zero:

- selector decoding;
- selector interning;
- `Value::class()` for the scalar guard;
- inline-cache probes;
- hierarchy lookup;
- method lookup;
- `MethodObject` lookup;
- source frame creation;
- native activation;
- `NativeMethodContext`;
- `InvocationLayout`;
- `ArgumentView`;
- argument `Vec`;
- type/conformance environment materialization;
- bilateral scratch reserve/release;
- bilateral candidate arming/probing.

The instruction contract is considered violated if implementation convenience causes those layers to reappear.

---

## 21. Stack-resident hit implementation

Baseline binary implementation shape:

```rust
let len = self.stack.len();
let lhs = self.stack[len - 2];
let rhs = self.stack[len - 1];

match execute_resolved(site, lhs, rhs)? {
    RuntimeIntrinsicOutcome::Hit(result) => {
        self.stack[len - 2] = result;
        self.stack.truncate(len - 1);
    }

    RuntimeIntrinsicOutcome::Miss => {
        branch_to_miss(...);
    }
}
```

The exact stack API may differ, but the baseline must not stage operands through a separate argument container.

For allocating slow paths, operands remain rooted on the VM stack until allocation is complete and result publication is safe.

---

## 22. Quickened input plans do not change portable semantics

Later materialization may recognize producer patterns and use:

```rust
RuntimeIntrinsicInputPlan::UnaryLocal(...)
RuntimeIntrinsicInputPlan::BinaryLocalLocal(...)
RuntimeIntrinsicInputPlan::BinaryLocalConst(...)
RuntimeIntrinsicInputPlan::BinaryConstLocal(...)
```

This does not create new portable bytecodes.

A quickened site must be observationally equivalent to executing the original producer bytecodes plus intrinsic instruction.

The materializer must not skip a producer if:

- it is a branch target;
- debugger/step accounting requires independent execution;
- stack/provenance metadata would become inconsistent;
- any side effect is possible;
- any validation invariant cannot be preserved.

---

## 23. Predicate/branch fusion

A later resolved execution plan may fuse:

```text
TryRuntimeIntrinsic comparison
JumpIfFalse
```

or:

```text
RuntimeIntrinsic comparison
JumpIfFalse
```

into direct compare-and-branch behavior.

Requirements:

- the comparison contract guarantees a Boolean result;
- the Boolean value has no other consumer;
- branch provenance/source semantics remain correct;
- exact stepping/debug mode can fall back to ordinary bytecodes when required;
- the portable instruction stream remains valid independently of fusion.

Do not add per-comparison branch opcodes to the portable ABI.

---

## 24. Safepoint and execution-control semantics

The baseline intrinsic instruction counts as one interpreter instruction for the VM's existing execution-control model.

RIF does not bypass the dispatch loop's normal legal safepoint boundary.

If the intrinsic kernel allocates, all GC rooting rules apply.

Future micro-op runs may amortize dispatch boundaries only under the separately specified execution-control conditions; that optimization must not retroactively weaken baseline bytecode semantics.

---

## 25. Source span

Both intrinsic instructions carry/use the same logical source span as the call/operator they replace.

Kernel errors therefore attribute to the original Telos site.

Do not assign a synthetic native/helper span.

Where current chunks maintain a parallel span table, use the existing `span_at`/central span access convention.

---

## 26. Disassembly

Disassembly joins the site index with cold semantic metadata.

Target form:

```text
TryRuntimeIntrinsic(
  site=3,
  op=NumberMul,
  representation=Guarded(ImmediateIntImmediateInt),
  coverage=FastShapeOnly,
  operands=2,
  miss=+N
)

RuntimeIntrinsic(
  site=7,
  op=FloatIsFinite,
  representation=Guaranteed { shape=Float, basis=CanonicalDomain },
  operands=1
)
```

Disassembly may be verbose. Runtime execution must not pay for that description.

---

## 27. Malformed instruction behavior

A malformed in-memory or decoded instruction must never trigger unchecked indexing or undefined behavior.

Reject/error on:

- invalid site index;
- operand count mismatch;
- impossible operation/representation combination;
- `RuntimeIntrinsic` referencing a site that requires a normal miss edge;
- `TryRuntimeIntrinsic` referencing an authority not admitted for fallback semantics;
- invalid relative branch target;
- stack underflow on either edge;
- artifact/site identity mismatch.

Most malformed portable cases are rejected during formal admission before materialization.

---

## 28. Validation matrix

| Instruction | Representation proof | Coverage | Normal miss edge |
|---|---|---|---|
| `TryRuntimeIntrinsic` | Guarded | FastShapeOnly | yes |
| `TryRuntimeIntrinsic` | Guarded | CompleteSemanticDomain | only for cases outside covered semantic domain |
| `TryRuntimeIntrinsic` | Guaranteed | FastShapeOnly | normally unnecessary; validator should reject unless another partiality reason exists |
| `RuntimeIntrinsic` | Guaranteed | FastShapeOnly or CompleteSemanticDomain | no |
| `RuntimeIntrinsic` | Guarded | any | reject for baseline architecture |

The validator may tighten this matrix further for particular operation contracts.

---

## 29. First numeric lowering target

For a proven exact Int binary operator with immediate fast lane:

```text
produce lhs
produce rhs
TryRuntimeIntrinsic(site, operands=2, miss=cold_generic)
hot continuation
...
cold_generic:
  existing exact/bilateral invocation path
```

The hit path does not reserve bilateral scratch.

The miss block may perform whatever preservation/scratch work the existing generic path requires.

---

## 30. Compatibility landing checklist

When the bytecodes are implemented:

1. inspect current `Bytecode::VARIANTS`;
2. inspect final dense indices;
3. preserve 8-byte bytecode size;
4. allocate next free portable tags;
5. bump portable bytecode ABI from implementation-time HEAD;
6. update portable manifest;
7. update branch/control-flow classification;
8. update stack transfer;
9. update capture/materialize conversions;
10. update disassembly;
11. update opcode histograms/names;
12. update VM exhaustive match;
13. add malformed instruction tests;
14. add source-free artifact round-trip tests;
15. benchmark the mere presence of the new arms against a layout-controlled baseline.

The last requirement is important: Telos has observed interpreter-layout sensitivity even for never-executed opcode arms. RIF must measure both **structural semantic savings** and **interpreter-layout effects**.
