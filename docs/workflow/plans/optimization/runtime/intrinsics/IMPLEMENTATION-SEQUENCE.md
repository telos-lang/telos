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

### opt.runtime.ecom-attribution — attribution/counters

Provides baseline counts used to choose/measure operator families.

### opt.call.statically-selected-direct-invoke — selected direct invocation

Remains the fallback optimization when target discovery can be skipped but callable activation cannot.

RIF does not subsume opt.call.statically-selected-direct-invoke.

### opt.bytecode.interpreter-frame-registerization — frame/registerization work

May reduce interpreter overhead globally. RIF should be rebenchmarked after major dispatch-loop/frame changes.

### opt.runtime.safepoint-polling-fast-path — safepoint/reactor fast path and batching legality

Reduces per-dispatch common prefix cost and owns the shared legality contract for executing multiple logical bytecodes between service points.

Baseline RIF can land before opt.runtime.safepoint-polling-fast-path because one intrinsic remains one ordinary dispatch-loop opcode.

However, opt.bytecode.runtime-input-quickening producer quickening, opt.bytecode.predicate-branch-fusion predicate/branch fusion, and opt.runtime.intrinsic-micro-runs micro-runs may physically remove dispatch-loop iterations only after they can consume opt.runtime.safepoint-polling-fast-path's service-cadence/batching contract.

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

# Phases 6–7 — atomic portable artifact + bytecode/VM executable surface

## Goal

Land the exhaustive executable surface and its portable representation as one buildable unit.

The live repository's artifact pipeline exhaustively matches both `Bytecode` and `ExecutableSemanticPool`. Therefore adding the RIF instructions/pool fields independently from artifact conversion is not a clean merge seam.

Preparatory executor/kernel helpers from Phases 4–5 may land earlier. The following surfaces land atomically.

## Owners

```text
telos-core/src/chunk.rs
telos-core/src/bytecode.rs
telos-core/src/vm/dispatch.rs
new runtime-intrinsic VM helper module
telos-core/src/disasm.rs

telos-compiler-artifact/src/executable/semantic.rs
telos-compiler-artifact/src/executable/instruction.rs
telos-compiler-artifact/src/executable/mod.rs
telos-compiler-artifact/src/executable/image.rs

telos-core/src/artifact/semantic.rs
telos-core/src/artifact/instruction.rs
telos-core/src/artifact/validate.rs
telos-core/src/artifact/semantic_materialize.rs
```

## Implement executable surface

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

Add the cold executable proof table and compact resolved runtime table.

Preserve:

```text
size_of::<Bytecode>() == 8
```

## Implement portable surface

At implementation-time HEAD, allocate:

- next executable schema;
- next portable bytecode ABI;
- next free portable tags.

If the audited V36/V18/tag-156 baseline is unchanged, these are V37/V19/tags 157–158.

Add portable tagged forms for:

- operation;
- shape;
- representation proof;
- exact-callable authority;
- coverage;
- RIF semantic site.

Add `PortableSemanticPoolV1.runtime_intrinsics`, the pre-next-schema conversion, instruction manifest entries, `RuntimeIntrinsicSite` operand domain, row accounting, and compatibility feature detection.

## Formal admission/materialization

Implement:

- stable callable validation;
- exact native anchor/`PrimitiveKey` validation;
- operation/shape/proof/coverage validation;
- asymmetric `TryRuntimeIntrinsic` stack transfer;
- source-free materialization to cold proof + compact resolved site;
- hostile row/instruction rejection.

## VM integration

Implement:

- compact out-of-line executor dispatch;
- raw representation guard;
- stack-resident operand ABI;
- hit/miss semantics;
- canonical error propagation;
- counters;
- disassembly.

## Exit gate

A source-captured or hand-built first numeric site can:

```text
capture
-> encode
-> decode without source
-> formally admit
-> materialize IntMulI64
-> execute hit/miss
```

and:

- forged callable/operation/anchor rows are rejected before execution;
- successful scalar hit performs no method/native activation;
- the build contains no unsupported source-only RIF executable format.

---

# Phase 8 — deferred cold-block compiler infrastructure

## Goal

Make intrinsic hit fall through without pre-paying generic fallback preservation.

## Owners

Compiler function/chunk finalization and expression lowering.

## Implement

- deferred cold-block record list on the per-function compiler state;
- source-span preservation;
- miss-offset patching;
- backward rejoin jump;
- capture `FunctionState.num_locals` as historical active local depth;
- dedicated low-level deferred scratch emitter that updates `max_slots` but does **not** mutate lexical `locals`, `num_locals`, or `local_names`;
- deterministic emission after the normal terminal `Return` but before `max_slots` is frozen, `FunctionState` is popped, or `Chunk::fuse_superinstructions()` runs;
- one flush path used by every callable-finalization form.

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

Float lanes remain guarded by default. opt.proof.guaranteed-representation-proofs may later eliminate representation guards only where a durable physical-representation proof permits.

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

# Phase 15 — post-emission transform safety + execution-control prerequisite

## opt.bytecode.cfg-transform-safety: complete CFG/branch inventory

Before any RIF transform physically skips logical bytecodes:

- centralize every in-memory relative branch form;
- include existing `TryInvokeExact`, `JumpIfUnsupported`, `ArmBilateralCandidate`, ordinary jumps/guards, and RIF's `TryRuntimeIntrinsic`;
- migrate `Chunk::branch_targets()` / `fuse_superinstructions()` to the complete inventory;
- expose a conservative independent-entry barrier;
- preserve source/provenance/IP-indexed side-table invariants without relayout.

## opt.runtime.safepoint-polling-fast-path: service-cadence legality

The live VM currently executes `check_execution_control()` and `service_gc_safepoint()` before every opcode.

opt.runtime.safepoint-polling-fast-path must define when multiple nonallocating/nonreentrant logical operations may physically execute between service points.

## Exit gate

Post-emission optimizers can prove both:

```text
no independent CFG entry into skipped instructions
AND
physical dispatch elision is legal under shared execution-control policy
```

---

# Phase 16 — producer/input quickening

Depends on: **opt.bytecode.cfg-transform-safety + opt.runtime.safepoint-polling-fast-path**.

## Implement

Resolved input plans:

```text
UnaryLocal
BinaryLocalLocal
BinaryLocalConst
BinaryConstLocal
```

Pattern matching must respect:

- complete independent-entry inventory;
- source spans/provenance;
- stack transfer;
- debugger/step mode;
- execution-control service cadence;
- side effects;
- validator assumptions.

A conditional quickened miss reconstructs the exact logical operand stack before branching to the canonical fallback.

## Exit gate

Representative local-heavy arithmetic loops retire fewer physical interpreter instructions without portable ABI growth or service-cadence changes.

---

# Phase 17 — predicate + branch fusion

Depends on: **opt.bytecode.cfg-transform-safety + opt.runtime.safepoint-polling-fast-path**.

## Implement

Materialization recognizes a trusted Boolean intrinsic followed by its sole-consumer conditional branch.

Resolved plan executes:

```text
guard/representation lane
compare or predicate
branch
```

without Telos Bool materialization.

The portable bytecode remains unchanged.

The fusion is rejected whenever:

- the branch/predicate interior has an independent CFG entry;
- exact stepping requires both logical operations;
- opt.runtime.safepoint-polling-fast-path says an intervening service point is required.

## Exit gate

Instruction/stack counters prove transient Bool and branch-consumer dispatch disappear with semantic, CFG, and execution-control parity.

---

# Phase 18 — guaranteed representation proofs

Ticket: **[opt.proof.guaranteed-representation-proofs](../../../../tasks/open/opt.proof.guaranteed-representation-proofs.md)**.

## Goal

Give `RuntimeRepresentationProof::Guaranteed` a sound compiler/semantic owner.

## Implement

Implement the first formally admissible guarantee basis:

```text
CanonicalDomain
```

The trusted exact callable/operation semantic domain must prove that every legal operand value has one physical representation under the current runtime ABI.

Initial candidates are validated Float/Bool/Char domains.

Explicitly reject:

```text
Int -> ImmediateInt
```

under `CanonicalDomain`, because LargeInt is legal.

Do not add compiler-local constant/range/dataflow guarantees in this phase. Those require a separately ratified stable evidence/certificate design that formal artifact admission can independently verify.

## Exit gate

At least one non-folded hot site lowers to `RuntimeIntrinsic` and executes with zero release-mode representation guard, with source-free proof/admission parity.

---

# Phase 19 — read-only structural intrinsics

Implement in measured order:

1. collection length;
2. String byte count;
3. indexed reads with inline Option wrapping;
4. tuple/data projection where no stronger dedicated bytecode exists;
5. String raw equality;
6. String hash;
7. Bytes reads.

Use canonical storage helpers.

## Exit gate

Zero-allocation operations remain allocation-free and source/artifact results match generic paths.

---

# Phase 20 — certified source wrappers

Implement:

- wrapper certificate type;
- stable body/semantic digest;
- delegated callable/operation;
- semantic/compiler normalization versions;
- artifact schema extension if required;
- formal admission;
- semantic publication.

First targets are measured one-to-one wrappers whose delegated structural intrinsic already exists.

## Exit gate

Body mutation invalidates the certificate and restores ordinary invocation.

---

# Phase 21 — complete-domain integer lanes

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
- parity under integer resource limits;
- no material regression to the common immediate lane.

---

# Phase 22 — equality/hash witnesses and iterators

Only after opt.call.statically-selected-direct-invoke/conformance-target architecture is stable and post-scalar profiling justifies it, extend the substrate to:

- canonical integer/String/etc. equality/hash witnesses;
- Map/Set hot witnesses;
- Range stepping;
- canonical iterator advancement.

These are protocol-kernel specializations, not baseline scalar RIF.

---

# Phase 23 — mutation intrinsics

Blocked until exact mutation contracts are complete for:

- heap byte accounting;
- GC/write barriers;
- rooting;
- resource limits;
- aliasing/versioning.

Do not start earlier.

---

# Phase 24 — intrinsic micro-runs

Ticket: **[opt.runtime.intrinsic-micro-runs](../../../../tasks/planned/opt.runtime.intrinsic-micro-runs.md)**.

This is an evidence-gated post-opt.bytecode.runtime-input-quickening/012, post-opt.runtime.safepoint-polling-fast-path optimization.

Proceed only if profiling still shows interpreter dispatch as a material cost.

Execute short certified nonallocating/nonreentrant runs under one dispatch only when:

- no service point is due under the shared opt.runtime.safepoint-polling-fast-path contract;
- exact stepping does not require individual dispatch;
- every operation is micro-run eligible;
- bailout/error state reconstruction is exact.

If the remaining dispatch cost is not material, leave opt.runtime.intrinsic-micro-runs unimplemented.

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
