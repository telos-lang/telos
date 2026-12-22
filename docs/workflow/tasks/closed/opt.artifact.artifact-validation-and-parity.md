---
ticket_code: T0008
---

# opt.artifact.artifact-validation-and-parity — Artifact persistence, formal admission, and source-free parity

Priority: **P0 cross-cutting**  
State: **CLOSED / VERIFIED**  
Depends on: opt.proof.runtime-intrinsic-identity-and-proof data model; opt.bytecode.bytecode-and-vm-execution executable/bytecode structures.  
Blocks source-free completion of: opt.runtime.numeric-int-float-fast-paths, opt.runtime.immediate-value-fast-paths, opt.data.structural-stdlib-fast-paths, opt.runtime.source-wrapper-intrinsics, opt.runtime.protocol-kernel-specialization, opt.bytecode.scratch-free-hot-lowering, opt.call.selected-call-intrinsic-lowering, opt.bytecode.runtime-input-quickening, opt.bytecode.predicate-branch-fusion, opt.runtime.complete-domain-largeint-lanes.

## 1. Objective

Make runtime-intrinsic authority and execution fully portable through the executable artifact pipeline:

```text
source compilation
-> capture
-> encode
-> source unavailable
-> decode
-> formal admission
-> materialize
-> execute same intrinsic path
```

No runtime-intrinsic feature is complete if it only works while compiler/source state is still resident.

The artifact persists **stable semantic proof**, not trusted process-local runtime state.

---

## 2. Normative references

- [../ARTIFACT-CONTRACT.md](../../plans/optimization/runtime/intrinsics/ARTIFACT-CONTRACT.md)
- [../DATA-MODEL.md](../../plans/optimization/runtime/intrinsics/DATA-MODEL.md)
- [../BYTECODE-CONTRACT.md](../../plans/optimization/runtime/intrinsics/BYTECODE-CONTRACT.md)
- [../SEMANTIC-AUTHORITY.md](../../plans/optimization/runtime/intrinsics/SEMANTIC-AUTHORITY.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)

---

## 3. Implementation-time compatibility baseline

At ratification baseline:

```text
latest executable schema      = V36
portable bytecode ABI         = V18
highest portable opcode tag   = 156
Bytecode::VARIANTS            = 156
```

If unchanged at implementation landing:

```text
EXECUTABLE_SCHEMA_V37
PORTABLE_BYTECODE_ABI_V19
TryRuntimeIntrinsic tag 157
RuntimeIntrinsic tag 158
```

These are conditional reservations.

Before editing compatibility constants:

1. inspect live executable schema constants;
2. inspect live portable bytecode ABI;
3. inspect live instruction manifest;
4. allocate the next free values;
5. never renumber historical tags.

---

## 4. Portable operation identity

Add an explicit tagged portable enum:

```text
PortableRuntimeIntrinsicOperationV1
```

Do not encode Rust enum discriminants directly.

Initial tags cover the operations actually implemented by the first campaign.

Once published, tags are append-only.

Unknown tags fail decode/admission according to existing tagged-codec rules.

---

## 5. Portable fast shape

Add:

```text
PortableRuntimeIntrinsicFastShapeV1
```

with explicit stable tags for implemented representation shapes.

Do not serialize a compiler-internal type ID or VM class ID.

The shape describes portable physical-execution intent such as:

```text
ImmediateIntImmediateInt
FloatFloat
Bool
Char
...
```

---

## 6. Portable representation proof

Persist guarded/guaranteed explicitly:

```text
PortableRuntimeRepresentationProofV1
    Guarded(shape)
    Guaranteed {
        shape,
        basis: CanonicalDomain
    }
```

Admission does not blindly trust `Guaranteed`.

For the first admitted basis, `CanonicalDomain`, it independently checks the trusted operation descriptor and exact callable semantic domain prove that **every** legal runtime operand has the declared physical shape.

A forged Int site claiming `CanonicalDomain -> ImmediateIntImmediateInt` must be rejected because LargeInt is a legal Int representation.

Do not admit compiler-local range/dataflow guarantees in the baseline artifact format without a separately ratified stable certificate/evidence row.

---

## 7. Portable authority

Baseline schema accepts:

```text
ExactCallable
```

only.

Do not add `CertifiedWrapper` to the wire contract until opt.runtime.source-wrapper-intrinsics lands with a source-free wrapper certificate validator.

If wrapper authority lands later, it receives a new explicit authority tag and, if required by repository compatibility policy, a new executable schema increment.

---

## 8. Portable coverage

Add:

```text
FastShapeOnly
CompleteSemanticDomain
```

as explicit stable portable variants.

Admission proves the selected operation descriptor supports the claimed coverage.

A hostile artifact cannot claim `CompleteSemanticDomain` to suppress fallback.

---

## 9. Portable semantic site

Add a row equivalent to:

```rust
record!(PortableRuntimeIntrinsicSiteV1 {
    operation: PortableRuntimeIntrinsicOperationV1,
    callable: StableCallableRef,

    representation: PortableRuntimeRepresentationProofV1,
    authority: PortableRuntimeIntrinsicAuthorityV1,
    coverage: PortableRuntimeIntrinsicCoverageV1,

    orientation: Option<PortableBilateralOrientationV1>,

    native_anchor: Option<NativeAnchorId>,
});
```

The exact macro/form follows live artifact conventions.

Do not persist runtime executor identity or host pointers.

---

## 10. Portable semantic pool

Add:

```rust
runtime_intrinsics: Vec<PortableRuntimeIntrinsicSiteV1>
```

to the current semantic pool representation.

Update:

- row counting;
- row limits;
- allocation-budget accounting;
- empty-pool helpers;
- codec fixtures;
- semantic pool equality/canonicalization where applicable;
- schema conversion.

---

## 11. Pre-schema compatibility

If the implementation baseline remains V36, add a pre-V37 semantic-pool form equivalent to the old current pool.

Upgrade:

```text
old -> current
runtime_intrinsics = []
```

Downgrade:

```text
current -> old
allowed only when runtime_intrinsics.is_empty()
```

Reject nonempty downgrade.

Do not silently discard proof rows.

---

## 12. Portable instruction manifest

Add:

```text
TryRuntimeIntrinsic
RuntimeIntrinsic
```

using the next free portable tags.

Add:

```text
OperandDomainV1::RuntimeIntrinsicSite
```

for the site operand.

Control-flow classification:

```text
TryRuntimeIntrinsic = ConditionalBranch
RuntimeIntrinsic    = Fallthrough
```

Update manifest self-tests that enumerate branch tags.

---

## 13. Portable stack transfer

`TryRuntimeIntrinsic`:

```text
miss/taken:
    pop 0
    push 0

hit/fallthrough:
    pop operands
    push 1
```

`RuntimeIntrinsic`:

```text
pop operands
push 1
```

Structural validation checks stack depth independently of semantic materialization.

---

## 14. Capture — semantic proof

In the artifact semantic capture layer:

1. map operation to portable tag;
2. convert exact `CallableId` to `StableCallableRef`;
3. convert representation proof;
4. convert authority;
5. convert coverage;
6. preserve bilateral orientation;
7. locate/capture exact native anchor;
8. verify exact native `PrimitiveKey` mapping during capture;
9. preserve deterministic site ordering.

Do not capture:

- `ResolvedRuntimeIntrinsic`;
- runtime flags;
- input quickening plan;
- function pointer;
- world generation;
- VM object handle.

---

## 15. Capture — instructions

Add exhaustive conversions:

```text
Bytecode::TryRuntimeIntrinsic
  <-> PortableInstructionV1::TryRuntimeIntrinsic

Bytecode::RuntimeIntrinsic
  <-> PortableInstructionV1::RuntimeIntrinsic
```

Preserve:

- site;
- structural operand count;
- miss offset.

No duplicated operation identity in the instruction.

---

## 16. Formal site admission

Add dedicated validation, conceptually:

```text
validate_runtime_intrinsic_sites(...)
```

For every row prove:

1. operation is known;
2. shape is legal for operation;
3. proof mode is legal;
4. every guaranteed site has a known guarantee basis and that basis independently validates against the trusted operation/callable domain;
5. coverage is legal;
6. stable callable exists;
7. callable is the exact canonical callable accepted by runtime-intrinsic registry;
8. authority class is supported;
9. native site has native anchor;
10. anchor resolves to exact `PrimitiveKey`;
11. typed arm matches;
12. anchor maps to same operation in current native catalog;
13. callable and anchor identity agree;
14. orientation is valid;
15. operation structural descriptor exists;
16. exact callable binding + shape + coverage resolves to a trusted execution-lane contract;
17. no artifact-supplied field widens runtime behavior.

Any failure rejects before execution.

---

## 17. Formal instruction admission

For every intrinsic instruction:

- site index is in range;
- referenced site is admitted;
- `operands` equals the trusted operation structural descriptor operand count;
- branch target is valid for `TryRuntimeIntrinsic`;
- incoming stack is sufficient;
- edge-specific stack transfer is valid.

Reject baseline:

```text
RuntimeIntrinsic + Guarded(site requiring normal miss)
```

unless a later ratified contract explicitly allows a guarded complete-domain executor with no normal miss.

---

## 18. Native compatibility

Add `runtime_intrinsic` to native catalog fingerprinting in opt.proof.runtime-intrinsic-identity-and-proof.

opt.artifact.artifact-validation-and-parity verifies artifact compatibility actually observes that field.

Test:

```text
same callable/signature
different runtime_intrinsic mapping
=> stale executable rejected
```

Preserve existing native executable ABI digest checks.

Skipping native activation on a hit does not waive native semantic compatibility.

---

## 19. Materialization

After admission, materialize two products:

### Cold proof

```text
ExecutableRuntimeIntrinsicProof
```

with callable/native/orientation/proof data.

### Hot site

```text
ResolvedRuntimeIntrinsic
```

with:

```text
executor
Stack input plan
flags derived from the exact execution-lane contract
```

Operation + exact callable binding + representation shape + coverage resolve once to both the executor and its trusted execution-lane contract.

Do not leave the VM to reconstruct executor selection per hit.

---

## 20. Derived flags

Materialization derives behavior flags from the trusted exact execution-lane contract selected by the admitted exact binding + shape + coverage.

Artifact does not author:

- allocation flag;
- reentrancy flag;
- decline flag;
- branch-fusion eligibility;
- quickening eligibility;
- native-context requirement.

Add hostile tests proving those fields cannot be forged because they are not persisted as authority.

---

## 21. No serialized runtime state

Explicitly prohibit serialization of:

- function pointers;
- `ObjRef`;
- runtime `ClassId` authority;
- method object;
- inline cache;
- world generation;
- quickened input plan;
- branch-fused plan;
- performance counters.

These are materialization/runtime concerns.

---

## 22. Source-free forcing acceptance

For `NumberMul`:

```text
compile source
-> verify RIF proof/site
-> capture executable
-> encode
-> remove/unavailable source
-> decode
-> formal admission
-> materialize
-> verify IntMulI64 resolved site
-> execute immediate hit
-> execute representation miss
-> compare ordinary path
```

Require identical result/error/provenance.

---

## 23. Hostile artifact matrix

Mutate a valid artifact one field at a time.

Reject:

- out-of-range intrinsic site;
- unknown operation tag;
- operation/shape mismatch;
- invalid `Guaranteed`;
- `CanonicalDomain` guarantee on a semantic domain with multiple physical representations (for example Int immediate/LargeInt);
- invalid coverage;
- nonexistent stable callable;
- callable mapped to different operation;
- missing native anchor;
- native anchor for different callable;
- native anchor for wrong typed arm;
- native anchor mapped to another operation;
- invalid orientation;
- operand count mismatch;
- invalid miss target;
- stack-underflow edge;
- unconditional bytecode referencing a fallback-requiring site;
- old-schema downgrade with nonempty intrinsic rows.

All fail before VM execution.

---

## 24. Codec tests

Add:

- current-schema round trip;
- current-bytecode-ABI round trip;
- old schema with empty RIF vector upgrade;
- downgrade rejection with nonempty RIF vector;
- unknown tag rejection;
- semantic row count accounting;
- instruction manifest count/control-flow assertions.

---

## 25. Disassembly/source map parity

After source-free materialization, disassembly must still be able to show:

```text
operation
representation proof
authority
coverage
site index
miss offset
```

using cold proof metadata.

Runtime source span/call-site attribution must match source execution.

---

## 26. Quickening/fusion persistence rule

opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion runtime quickening/fusion is not serialized.

Test that:

- portable image remains identical in semantic meaning without quickening;
- disabling quickening still executes correctly;
- a loaded artifact can choose different runtime-local quickening policy without schema change.

---

## 27. Wrapper extension hook

When opt.runtime.source-wrapper-intrinsics lands, add a typed wrapper-certificate portable row/reference.

Do not overload `native_anchor` with wrapper digest data.

The wrapper schema must remain source-free admissible.

---

## 28. Implementation-time source owners

Expected files include:

```text
telos-compiler-artifact/src/executable/mod.rs
telos-compiler-artifact/src/executable/instruction.rs
telos-compiler-artifact/src/executable/semantic.rs
telos-compiler-artifact/src/executable/image.rs
telos-compiler-artifact/src/executable/compatibility.rs

telos-core/src/artifact/instruction.rs
telos-core/src/artifact/semantic.rs
telos-core/src/artifact/validate.rs
telos-core/src/artifact/semantic_materialize.rs
```

Refresh exact file ownership before editing; repository structure may evolve.

---

## 29. Non-goals

opt.artifact.artifact-validation-and-parity does not:

- define semantic authority;
- decide operation eligibility;
- run a method resolver;
- serialize quickening state;
- serialize host executor pointers;
- trust compiler-emitted proof without admission;
- preserve obsolete fixed V33 assumptions.

---

## 30. Exit criteria

opt.artifact.artifact-validation-and-parity is complete when:

1. the first RIF semantic site/instructions round-trip through the current executable format;
2. source is unnecessary for load-time authority reconstruction;
3. hostile intrinsic proof is rejected before VM execution;
4. the runtime materializes the same compact executor as source compilation;
5. source and artifact execution have identical hit/miss/error behavior;
6. native mapping changes invalidate stale artifacts;
7. implementation uses the actual next schema/ABI/tags from landing-time HEAD rather than stale plan numbers.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
