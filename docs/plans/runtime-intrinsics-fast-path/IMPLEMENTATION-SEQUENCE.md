# Runtime intrinsic implementation sequence

Status: **RATIFIED IMPLEMENTATION PLAN**

This sequence is deliberately ordered so each patch establishes one invariant before the next layer depends on it. The implementation must not begin by adding a broad opcode/catalog surface and then retrofit semantic proof afterward.

The forcing strategy is:

```text
prove authority
  -> factor one canonical kernel
  -> materialize one compact executor
  -> persist it source-free
  -> lower one hot site without scratch/activation
  -> verify structural removal
  -> measure
  -> expand
```

---

## 1. Cross-plan dependencies

RIF depends on, but does not block on completion of, several adjacent optimization units.

### RTO-001 — attribution/counters

Provides baseline counts used to choose/measure operator families.

### RTO-004 — selected direct invocation

Remains the fallback optimization when target discovery can be skipped but callable activation cannot.

RIF does not subsume RTO-004.

### RTO-007 — frame/registerization work

May reduce interpreter overhead globally. RIF should be rebenchmarked after major dispatch-loop/frame changes.

### RTO-008 — safepoint/reactor fast path

Reduces per-dispatch common prefix cost. RIF does not create its own safepoint system.

RIF can land before RTO-008, but final performance claims must be rechecked once the shared prefix changes.

---

# Phase 0 — baseline and implementation-time audit

## Goal

Freeze the actual branch facts before changing ABI/schema/code layout.

## Inspect

- current branch HEAD;
- `Bytecode::VARIANTS`;
- `size_of::<Bytecode>()`;
- current portable opcode maximum;
- current portable bytecode ABI;
- current executable schema;
- current native catalog fingerprint inputs;
- current bilateral compiler lowering;
- current native activation path;
- current integer/Float primitive kernels;
- current perf baseline.

## Required baseline facts at ratification time

```text
Bytecode::VARIANTS       = 156
size_of::<Bytecode>()    = 8
portable max tag         = 156
portable ABI             = V18
executable schema        = V36
```

Re-read before landing.

## Exit gate

A short implementation note records the exact live values and next free schema/ABI/tags.

---

# Phase 1 — common runtime-intrinsic vocabulary

## Owners

```text
telos-common/src/runtime_intrinsic.rs
telos-common/src/lib.rs
```

## Implement

- `RuntimeIntrinsicOperation`;
- `RuntimeIntrinsicFastShape`;
- `RuntimeRepresentationProof`;
- `RuntimeIntrinsicCoverage`;
- stable derives/documentation;
- operation → trusted execution contract descriptor interface.

Do not predeclare a huge speculative catalog.

The first implemented semantic operations should cover the forcing numeric slice and comparison family.

## Exit gate

Common types compile without depending on `telos-core` or VM state.

---

# Phase 2 — native metadata and canonical registry binding

## Owners

Likely:

```text
telos-native-meta
telos-native-macros
telos-native-surface-gen
telos-native-surface
telos-semantic runtime-intrinsic registry
chosen primitive modules
```

## Implement

Add native metadata:

```rust
runtime_intrinsic: Option<RuntimeIntrinsicOperation>
```

and declaration syntax such as:

```text
runtime_intrinsic = NumberMul
```

Add:

- macro parsing;
- generated surface field;
- accessor;
- native catalog fingerprint participation;
- canonical registry construction;
- duplicate/incompatible mapping validation.

## First forcing operation

Use one exact Int arithmetic operation already relevant to the runtime-optimization campaign as the first end-to-end forcing slice. The existing plan should keep that operation intentionally narrow until the substrate is proven.

After the forcing slice passes, add the remaining Int `+`, `-`, and `*` mappings together.

## Exit gate

An exact typed `PrimitiveKey` deterministically maps to exactly one trusted runtime intrinsic descriptor.

No bytecode emission yet.

---

# Phase 3 — semantic authority publication

## Owners

```text
telos-semantic
telos-core/src/modules/semantic_lowering.rs
bilateral/checker publication paths
selected-call publication paths
```

## Implement

- `RuntimeIntrinsicBinding`;
- `RuntimeIntrinsicSiteKey`;
- `RuntimeIntrinsicLoweringSpec`;
- `ModuleLoweringSemantics.runtime_intrinsics`;
- exact-callable eligibility gates;
- guarded/guaranteed representation proof;
- fast-shape/complete-domain coverage field;
- bilateral orientation identity;
- negative eligibility diagnostics/tests.

## First eligibility

Require:

```text
exact callable
single executable bilateral orientation
entry proven
no checked/intercepted boundary
no invocation-dependent call environment
decline proven/descriptor-total on fast shape
registered operation/shape
```

## Exit gate

Focused semantic tests prove:

- canonical exact numeric site publishes one intrinsic row;
- virtual/residual/two-orientation/boundary/env sites publish none;
- unrelated same-selector methods publish none.

---

# Phase 4 — canonical kernel extraction

## Owners

Initially:

```text
telos-core/src/primitive/number.rs
numeric helper modules as appropriate
```

## Implement

Factor immediate Int helpers for the forcing operation.

Then factor:

- add;
- subtract;
- multiply;
- comparison predicates.

Implement optimized i128 overflow normalization for immediate add/sub/mul.

Ordinary primitive execution must call the same helper.

## Exit gate

Primitive-path differential tests show no semantic change with RIF still disabled.

For non-overflow immediate results, allocation count remains zero.

---

# Phase 5 — executable proof and resolved runtime table

## Owners

Likely:

```text
telos-core/src/chunk.rs
new runtime-intrinsic execution module
artifact semantic materialization owner
```

## Implement

Cold proof:

```rust
ExecutableRuntimeIntrinsicProof
```

Hot runtime:

```rust
ResolvedRuntimeIntrinsic {
    executor,
    input_plan,
    flags,
}
```

Add semantic-pool vector/indexing and checked lookup.

Resolve operation + representation proof into compact executor identity.

Baseline input plan:

```text
Stack
```

## Exit gate

Unit construction can materialize one proof site to the expected executor without bytecode execution.

---

# Phase 6 — portable semantic schema

## Goal

Persist authority before source-level emission depends on it.

## Owners

```text
telos-compiler-artifact/src/executable/semantic.rs
telos-compiler-artifact/src/executable/mod.rs
telos-core/src/artifact/semantic.rs
telos-core/src/artifact/validate.rs
telos-core/src/artifact/semantic_materialize.rs
```

## Implement

If branch baseline remains V36:

```text
EXECUTABLE_SCHEMA_V37
```

Add explicit portable tagged forms for:

- operation;
- shape;
- representation proof;
- exact-callable authority;
- coverage.

Add `runtime_intrinsics` vector and pre-V37 compatibility conversion.

Implement site admission and source-free materialization.

## Exit gate

A semantic-pool-only executable with an intrinsic row round-trips and formally admits.

Forged callable/operation/anchor rows are rejected.

---

# Phase 7 — bytecode and VM execution substrate

## Owners

```text
telos-core/src/bytecode.rs
telos-core/src/vm/dispatch.rs
runtime-intrinsic VM helper module
telos-core/src/disasm.rs
telos-compiler-artifact/src/executable/instruction.rs
telos-core/src/artifact/instruction.rs
validator stack-transfer/control-flow owners
```

## Implement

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

If branch baseline remains unchanged:

```text
portable tags 157 / 158
portable ABI V19
```

Preserve:

```text
size_of::<Bytecode>() == 8
```

Implement:

- compact out-of-line executor dispatch;
- raw representation guard;
- stack-resident operand ABI;
- hit/miss semantics;
- canonical error propagation;
- counters;
- disassembly;
- artifact conversion;
- structural validation.

## Exit gate

Hand-constructed bytecode tests verify:

### hit

```text
[..., lhs, rhs] -> [..., result]
```

### miss

```text
[..., lhs, rhs] -> branch with [..., lhs, rhs]
```

and successful scalar hit performs no native activation or method lookup.

---

# Phase 8 — deferred cold-block compiler infrastructure

## Goal

Make intrinsic hit fall through without pre-paying generic fallback preservation.

## Owners

Compiler function/chunk finalization and expression lowering.

## Implement

- deferred cold-block record list per compiled function;
- source-span preservation;
- miss-offset patching;
- backward rejoin jump;
- captured active-local-depth support;
- cold-only scratch slot accounting;
- deterministic emission after normal terminal path.

## Exit gate

A synthetic compiler test emits:

```text
hot body
Return
cold block
```

with valid CFG/stack/local behavior and no normal fallthrough into cold code.

---

# Phase 9 — first bilateral scratch-free intrinsic lowering

## Owners

```text
telos-core/src/compiler/lib/expr.rs
```

## Replace

Current successful-path pattern:

```text
ReserveScratchLocal
operand evaluation/spill
GetLocal reload
candidate machinery
ReleaseScratchLocal
```

with:

```text
compile lhs
compile rhs
TryRuntimeIntrinsic miss -> deferred cold block
hot continuation
```

Cold block:

```text
ReserveScratchLocal
ReserveScratchLocal
spill operands
existing emit_bilateral_candidate
release scratch
Jump hot continuation
```

## Exit gate

For intrinsic hit:

```text
ReserveScratchLocal executions = 0
ReleaseScratchLocal executions = 0
TryInvokeExact executions      = 0
ArmBilateralCandidate          = 0
native activation              = 0
```

LargeInt/unsupported fast-shape miss still reaches the unchanged generic semantic path.

---

# Phase 10 — forcing Int performance gate

## Workload set

At minimum:

1. isolated operator loop;
2. existing Ecom workload containing the forcing operation;
3. generic operator regression controls;
4. source execution;
5. artifact-loaded execution.

## Measure separately

### Structural build

Counters enabled:

- intrinsic attempts;
- fast hits;
- representation misses;
- generic fallbacks;
- native activations;
- scratch instructions;
- allocations.

### Timing build

Counters disabled; ordinary release configuration.

Use repeated samples, warmups, median/dispersion, and layout controls.

## Decision gate

Proceed only if:

```text
semantic parity passes
AND source-free artifact parity passes
AND structural work is removed
AND no material whole-program regression is attributable to the new VM layout
```

A noisy/neutral microbenchmark does not justify broad catalog expansion until layout effects are understood.

---

# Phase 11 — complete immediate Int arithmetic family

After forcing slice acceptance, implement together:

```text
Int +
Int -
Int *
```

using:

- immediate i64 guard;
- one combined common miss branch where codegen permits;
- i128 overflow promotion;
- zero allocation when result fits immediate Int.

## Exit gate

Differential and allocation tests pass for all boundary values.

---

# Phase 12 — Int comparison predicates

Add:

```text
<
<=
>
>=
```

through the same selected-call intrinsic publication substrate.

These may require generic selected-call integration because current compiler syntax routing is not identical to the bilateral arithmetic path.

## Exit gate

Comparison loops show:

- no allocation;
- no overflow path;
- no method/native activation;
- immediate Bool result.

---

# Phase 13 — generic selected-call intrinsic lowering

## Goal

Remove bilateral syntax as the architectural boundary.

## Implement

One compiler hook that consumes `RuntimeIntrinsicLoweringSpec` before ordinary resolved invocation.

It supports:

- ordinary operators;
- unary methods;
- exact selected calls;
- later certified wrappers.

Use the same deferred cold fallback mechanism when needed.

## Exit gate

A non-bilateral canonical selected call executes through the same RIF substrate with no selector-based recognition in compiler/VM.

---

# Phase 14 — Float core

Add:

```text
Float +
Float -
Float *
Float <
Float <=
Float >
Float >=
isFinite
isNaN
isInfinite
```

Guaranteed Float lanes may eliminate representation guards where proof permits.

## Verification matrix

- +0.0;
- -0.0;
- NaN;
- infinities;
- subnormals;
- finite extremes;
- comparison unordered behavior;
- bit-sensitive semantics where specified.

---

# Phase 15 — predicate + branch fusion

## Implement

Materialization recognizes comparison/predicate followed by sole-consumer conditional branch.

Resolved plan executes:

```text
guard
compare/predicate
branch
```

without materializing a Telos Bool.

Portable bytecode remains unchanged.

## Exit gate

Instruction/stack counters prove transient Bool and extra branch-consumer work disappear with semantic parity.

---

# Phase 16 — producer/input quickening

## Implement

Resolved input plans:

```text
UnaryLocal
BinaryLocalLocal
BinaryLocalConst
BinaryConstLocal
```

Pattern matching must respect:

- branch targets;
- source spans;
- stack transfer;
- debugger/step mode;
- side effects;
- validator assumptions.

## Exit gate

Representative local-heavy arithmetic loop retires fewer interpreter instructions without portable ABI growth.

---

# Phase 17 — read-only structural intrinsics

Implement in measured order:

1. collection length;
2. String byte count;
3. indexed reads with inline Option wrapping;
4. tuple/data projection;
5. String raw equality;
6. String hash;
7. Bytes reads.

Use canonical storage helpers.

## Exit gate

Zero-allocation operations remain allocation-free and source/artifact results match generic paths.

---

# Phase 18 — certified source wrappers

## Implement

- wrapper certificate type;
- stable body/semantic digest;
- delegated callable/operation;
- semantic/compiler normalization versions;
- artifact schema extension if not already present;
- formal admission;
- semantic publication.

First targets are trivial canonical wrappers such as size/isSome/isNone-style APIs that add no behavior.

## Exit gate

Body mutation invalidates the certificate and restores ordinary invocation.

---

# Phase 19 — complete-domain integer lanes

## Goal

Stop using generic dispatch as the normal LargeInt slow path.

Implement:

```text
Immediate × LargeInt
LargeInt × Immediate
LargeInt × LargeInt
```

under complete-domain authority.

Borrow existing heap LargeInt operands rather than cloning them.

## Exit gate

LargeInt numeric workloads show:

- intrinsic slow-lane hits;
- zero generic redispatch for covered canonical operations;
- parity under integer resource limits.

---

# Phase 20 — equality/hash witnesses and iterators

Only after RTO-004/conformance-target architecture is stable, extend the substrate to:

- canonical integer equality/hash witnesses;
- Map/Set hot witnesses;
- Range stepping;
- canonical iterator advancement.

These are protocol-kernel specializations, not the baseline scalar RIF.

---

# Phase 21 — mutation intrinsics

Blocked until exact mutation contracts are complete for:

- heap byte accounting;
- GC/write barriers;
- rooting;
- resource limits;
- aliasing/versioning.

Do not start earlier.

---

# Phase 22 — intrinsic micro-runs

Post-RTO-008 optimization.

Execute short certified nonallocating/nonreentrant runs under one dispatch only when:

- no GC service due;
- no reactor service due;
- exact stepping does not require individual dispatch;
- every operation is micro-run eligible.

This is interpreter quickening, not JIT.

---

# Review discipline

Every implementation patch must state:

1. semantic invariant changed/introduced;
2. exact source owners touched;
3. artifact/schema impact;
4. bytecode/CFG impact;
5. allocation expectation;
6. negative eligibility tests;
7. source-free artifact tests;
8. structural counter expectation;
9. timing benchmark expectation;
10. explicit non-goals.

Avoid a mega-patch combining semantic proof, schema, VM execution, compiler CFG refactor, and broad catalog expansion.

---

# Stop conditions

Pause catalog expansion when any of the following occurs:

- intrinsic result differs from generic oracle;
- artifact-loaded behavior differs from source execution;
- successful scalar hit still performs method/native activation;
- successful bilateral hit still executes scratch machinery;
- zero-allocation lane allocates;
- guard miss rate is unexpectedly high;
- code-layout regression overwhelms structural savings;
- error/source provenance diverges;
- a wrapper cannot be certified without reproducing activation semantics.

Fix the invariant before adding more operations.

---

# Completion definition

The baseline RIF program is complete when:

```text
semantic proof
+ native registry
+ canonical kernels
+ executable proof
+ compact resolved executors
+ V(next) portable persistence/admission
+ TryRuntimeIntrinsic/RuntimeIntrinsic
+ scratch-free hot bilateral lowering
+ generic selected-call lowering
+ Int arithmetic/comparison
+ Float core
+ source-free parity
+ structural/performance instrumentation
```

are all implemented and measured.

Structural read/wrapper/protocol families may continue as follow-on expansion on the same substrate.
