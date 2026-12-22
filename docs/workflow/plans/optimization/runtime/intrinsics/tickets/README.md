# Runtime intrinsic fast-path ticket index

Lifecycle follows the linked canonical ticket. Verification and result labels apply only to the scope recorded there.

Status: **RATIFIED IMPLEMENTATION TICKET SET — RE-AUDITED**

Tickets are implementation slices, not independent semantic authorities. Every ticket inherits the ratified contracts in the parent directory, especially:

- [../ARCHITECTURE.md](../ARCHITECTURE.md)
- [../DECISIONS.md](../DECISIONS.md)
- [../DATA-MODEL.md](../DATA-MODEL.md)
- [../SEMANTIC-AUTHORITY.md](../SEMANTIC-AUTHORITY.md)
- [../BYTECODE-CONTRACT.md](../BYTECODE-CONTRACT.md)
- [../ARTIFACT-CONTRACT.md](../ARTIFACT-CONTRACT.md)
- [../LOWERING-CFG.md](../LOWERING-CFG.md)
- [../KERNEL-FACTORIZATION.md](../KERNEL-FACTORIZATION.md)
- [../SOURCE-MAP.md](../SOURCE-MAP.md)
- [../VERIFICATION.md](../VERIFICATION.md)

If a ticket conflicts with a ratified parent specification, the parent specification governs and the ticket must be corrected before implementation.

---

## Ticket register

| Ticket | Work | Priority | Main exit | Lifecycle |
|---|---|---:|---|---|
| [opt.proof.runtime-intrinsic-identity-and-proof](../../../../../tasks/closed/opt.proof.runtime-intrinsic-identity-and-proof.md) | operation vocabulary, native metadata, trusted descriptor, exact semantic proof | P0 | exact `NumberMul` site publishes guarded fast-shape proof | CLOSED |
| [opt.bytecode.bytecode-and-vm-execution](../../../../../tasks/closed/opt.bytecode.bytecode-and-vm-execution.md) | executable proof, compact resolved executor, bytecodes, stack-resident VM execution | P0 | hand-built hit executes kernel with zero dispatch/activation; miss preserves stack | CLOSED |
| [opt.runtime.numeric-int-float-fast-paths](../../../../../tasks/open/opt.runtime.numeric-int-float-fast-paths.md) | canonical Int/Float kernels and numeric rollout | P0 | `NumberMul` forcing slice accepted, then Int/Float families | OPEN |
| [opt.runtime.immediate-value-fast-paths](../../../../../tasks/closed/opt.runtime.immediate-value-fast-paths.md) | Bool/Char/Option immediate operations | P1 | immediate operations execute zero-allocation through common RIF substrate | CLOSED |
| [opt.data.structural-stdlib-fast-paths](../../../../../tasks/closed/opt.data.structural-stdlib-fast-paths.md) | String/collection read-only structural kernels | P1 | raw structural reads skip lookup/activation with exact storage semantics | CLOSED |
| [opt.runtime.source-wrapper-intrinsics](../../../../../tasks/closed/opt.runtime.source-wrapper-intrinsics.md) | durable source-wrapper certificates | P1–P2 | one canonical wrapper eliminates both source and delegated native activation | CLOSED |
| [opt.runtime.protocol-kernel-specialization](../../../../../tasks/open/opt.runtime.protocol-kernel-specialization.md) | iterator/hash/equality witness specialization | P2 | exact witness kernels remove repeated protocol dispatch | OPEN |
| [opt.artifact.artifact-validation-and-parity](../../../../../tasks/closed/opt.artifact.artifact-validation-and-parity.md) | portable proof, formal admission, source-free parity | P0 cross-cutting | first intrinsic survives capture/load without source; forged authority rejected | CLOSED |
| [opt.bytecode.scratch-free-hot-lowering](../../../../../tasks/closed/opt.bytecode.scratch-free-hot-lowering.md) | deferred cold fallback and scratch-free bilateral hit CFG | P0 | successful `NumberMul` hit executes zero scratch/candidate machinery | CLOSED |
| [opt.call.selected-call-intrinsic-lowering](../../../../../tasks/closed/opt.call.selected-call-intrinsic-lowering.md) | generic selected-call RIF lowering | P1 | comparisons/unary/structural calls use one selected-call intrinsic hook | CLOSED |
| [opt.bytecode.runtime-input-quickening](../../../../../tasks/open/opt.bytecode.runtime-input-quickening.md) | runtime local/constant input plans | P1 | producer dispatches removed under CFG + execution-control legality | OPEN |
| [opt.bytecode.predicate-branch-fusion](../../../../../tasks/open/opt.bytecode.predicate-branch-fusion.md) | predicate + conditional branch runtime fusion | P1 | compare/predicate branches without transient Bool under CFG + service-cadence legality | OPEN |
| [opt.runtime.complete-domain-largeint-lanes](../../../../../tasks/open/opt.runtime.complete-domain-largeint-lanes.md) | complete-domain Int/LargeInt semantic slow lanes | P1–P2 | covered LargeInt/mixed Int operations stay inside intrinsic authority | OPEN |
| [opt.runtime.intrinsic-micro-runs](../../../../../tasks/planned/opt.runtime.intrinsic-micro-runs.md) | short runtime-only intrinsic micro-runs | P2–P3 deferred | multiple validated nonallocating operations amortize one dispatch when justified | PLANNED |
| [opt.bytecode.cfg-transform-safety](../../../../../tasks/closed/opt.bytecode.cfg-transform-safety.md) | complete branch inventory and post-emission transform safety | P1 correctness prerequisite | no transform can skip an independently reachable instruction | CLOSED |
| [opt.proof.guaranteed-representation-proofs](../../../../../tasks/open/opt.proof.guaranteed-representation-proofs.md) | formally admissible canonical-domain representation guarantees | P1–P2 | one canonical domain uses `RuntimeIntrinsic` with zero representation guard | OPEN |

---

## Corrected dependency spine

The **forcing/core substrate** is:

```text
opt.proof.runtime-intrinsic-identity-and-proof
   │
   ├──────────────┐
   ▼              ▼
opt.bytecode.bytecode-and-vm-execution helpers   opt.runtime.numeric-int-float-fast-paths Phase A canonical NumberMul kernel
   │              │
   └──────┬───────┘
          ▼
opt.bytecode.bytecode-and-vm-execution bytecode/pool surface
+ opt.artifact.artifact-validation-and-parity artifact/admission
      (atomic landing seam)
          ▼
       opt.bytecode.scratch-free-hot-lowering
          ▼
NumberMul forcing acceptance
          ▼
       opt.call.selected-call-intrinsic-lowering
```

After the guarded scalar substrate is accepted:

```text
opt.call.selected-call-intrinsic-lowering
  ├─→ opt.runtime.immediate-value-fast-paths immediate values
  ├─→ opt.data.structural-stdlib-fast-paths structural reads
  ├─→ opt.runtime.source-wrapper-intrinsics certified wrappers
  ├─→ opt.runtime.complete-domain-largeint-lanes complete-domain Int
  ├─→ opt.proof.guaranteed-representation-proofs guaranteed representation proofs
  └─→ opt.runtime.protocol-kernel-specialization protocol specialization (after witness architecture/profile)
```

Dispatch-eliding runtime transformations have an additional correctness spine:

```text
opt.bytecode.bytecode-and-vm-execution + stable bytecode
        ↓
     opt.bytecode.cfg-transform-safety
        +
      opt.runtime.safepoint-polling-fast-path
        ↓
   ┌────┴────┐
   ▼         ▼
opt.bytecode.runtime-input-quickening   opt.bytecode.predicate-branch-fusion
   └────┬────┘
        + opt.runtime.safepoint-polling-fast-path
        ↓
opt.runtime.intrinsic-micro-runs only if remaining dispatch is still material
```

### Why opt.runtime.safepoint-polling-fast-path is a dependency for opt.bytecode.runtime-input-quickening/012

The live VM currently executes:

```text
check_execution_control
service_gc_safepoint
```

before every opcode.

Physically skipping `GetLocal`/`Constant`/branch bytecodes therefore changes service cadence. opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion may not enable that physical elision until the shared runtime has a legal batching contract.

### Why opt.bytecode.cfg-transform-safety is a dependency

The live `Chunk::branch_targets()` inventory is incomplete for all current conditional branches. opt.bytecode.cfg-transform-safety repairs that substrate before any optimizer relies on “not a branch target” to skip an instruction.

---

## P0 forcing campaign

The first complete campaign remains deliberately narrow:

```text
opt.proof.runtime-intrinsic-identity-and-proof
  operation identity
  native NumberMul mapping
  semantic exact-callable proof

opt.runtime.numeric-int-float-fast-paths Phase A
  canonical int_mul_i64 kernel
  i128 overflow normalization

opt.bytecode.bytecode-and-vm-execution preparatory runtime work
  cold/hot site types
  IntMulI64 executor helper
  stack-resident hit/miss logic

ATOMIC opt.bytecode.bytecode-and-vm-execution + opt.artifact.artifact-validation-and-parity landing
  executable proof/pool surface
  TryRuntimeIntrinsic / RuntimeIntrinsic
  next portable tags/ABI/schema
  capture/admission/materialization
  source-free parity

opt.bytecode.scratch-free-hot-lowering
  operand stack hot path
  deferred cold bilateral fallback
  zero scratch on hit

FORCING GATE
  semantic differential
  hostile artifact
  structural zero-count assertions
  allocation assertions
  layout-controlled timing
  Ecom regression controls
```

Do not broaden the catalog before this gate passes.

---

## Recommended implementation grouping

Avoid a single mega-PR, but also avoid artificial seams that cannot compile because Rust matches/destructuring are exhaustive.

### PR A — identity and semantic authority

```text
opt.proof.runtime-intrinsic-identity-and-proof
```

No bytecode/schema changes.

### PR B — forcing kernel and pre-surface runtime helpers

```text
opt.runtime.numeric-int-float-fast-paths Phase A kernel factoring
opt.bytecode.bytecode-and-vm-execution compact executor/helper types that do not yet add unsupported
Bytecode/ExecutableSemanticPool variants
```

Direct kernel/runtime helper tests.

### PR C — atomic executable + portable surface

```text
opt.bytecode.bytecode-and-vm-execution:
  executable semantic proof/pool surface
  TryRuntimeIntrinsic / RuntimeIntrinsic
  VM dispatch integration

opt.artifact.artifact-validation-and-parity:
  portable semantic rows
  portable instruction tags
  capture
  formal admission
  materialization
  compatibility/schema/ABI
```

This grouping is intentional: current artifact conversion exhaustively matches `Bytecode` and executable semantic-pool structure.

Do not merge a source-only bytecode/pool surface that the executable artifact cannot represent or explicitly reject.

### PR D — scratch-free compiler forcing integration

```text
opt.bytecode.scratch-free-hot-lowering
```

First source-level `NumberMul` end-to-end path.

### PR E — forcing measurements and Int family expansion

```text
opt.runtime.numeric-int-float-fast-paths remaining immediate Int arithmetic/comparisons
```

Only after forcing gate.

### PR F — generic selected-call integration

```text
opt.call.selected-call-intrinsic-lowering
```

Unlock unary/predicate/structural/wrapper families.

### PR G — scalar catalog expansion

Measured combinations of:

```text
opt.runtime.immediate-value-fast-paths
opt.data.structural-stdlib-fast-paths
opt.runtime.complete-domain-largeint-lanes
opt.proof.guaranteed-representation-proofs
opt.runtime.source-wrapper-intrinsics
opt.runtime.protocol-kernel-specialization
```

Do not bundle unrelated semantic families merely because they share the RIF executor.

### PR H — transform-safety substrate

```text
opt.bytecode.cfg-transform-safety
```

This can land independently and also repairs the existing superinstruction branch-target blind spot.

### PR I — dispatch-elision optimizations

Only after opt.bytecode.cfg-transform-safety + opt.runtime.safepoint-polling-fast-path:

```text
opt.bytecode.runtime-input-quickening
opt.bytecode.predicate-branch-fusion
```

They may land separately.

### PR J — optional micro-runs

```text
opt.runtime.intrinsic-micro-runs
```

Only if post-opt.bytecode.runtime-input-quickening/012 profiling justifies another execution layer.

---

## Cross-cutting acceptance requirements

Every ticket that adds an operation/executor inherits:

### Semantic

- exact callable or explicitly certified authority;
- no selector inference;
- no activation semantics silently skipped;
- canonical generic-path oracle.

### Representation

- semantic type is not physical representation;
- `Guaranteed` only through opt.proof.guaranteed-representation-proofs's formally admissible `CanonicalDomain` basis (or a later separately ratified evidence basis);
- Int remains guarded under `CanonicalDomain` because LargeInt is legal;
- compiler-local range/dataflow certainty is not enough for a hostile-artifact boundary;
- ambiguous/wrapped/multi-representation domains remain guarded.

### Artifact

- source-free capture/load parity;
- hostile proof rejection;
- no host pointer/runtime handle serialization.

### Hot path

- no method lookup;
- no callable/native activation;
- no argument ABI construction;
- no unintended allocation.

### Guard

- physical representation only;
- no `Value::class()` for ordinary scalar eligibility;
- no method/world checks per hit.

### Post-emission transforms

- complete independent-entry/branch barrier from opt.bytecode.cfg-transform-safety;
- no physical dispatch skipping outside the opt.runtime.safepoint-polling-fast-path service-cadence contract;
- no portable opcode explosion.

### Performance

- structural counters in instrumented build;
- timing in counter-free release build;
- interpreter-layout controls for opcode-bearing changes;
- whole-program regressions considered, not only microbenchmarks.

---

## Explicitly deferred work

### Mutation intrinsics

Do not create a mutation implementation ticket until heap accounting/write-barrier/rooting/resource contracts are ratified. opt.data.structural-stdlib-fast-paths records the blockers.

### Two-live-candidate bilateral intrinsic selection

Not part of baseline. It requires a separate semantic design for preference/override/private-decline behavior.

### Speculative current-world intrinsic authority

Not part of baseline. Exact-callable authority is sufficient for the first architecture.

These must not leak into P0/P1 work as “small follow-ups.”

---

## Completion definition

### Core RIF

Implementation-complete when:

```text
opt.proof.runtime-intrinsic-identity-and-proof
opt.bytecode.bytecode-and-vm-execution
opt.runtime.numeric-int-float-fast-paths core guarded numeric scope
opt.artifact.artifact-validation-and-parity
opt.bytecode.scratch-free-hot-lowering
opt.call.selected-call-intrinsic-lowering
```

are accepted with their verification gates.

### Advanced scalar/domain expansion

```text
opt.runtime.immediate-value-fast-paths
opt.data.structural-stdlib-fast-paths
opt.runtime.source-wrapper-intrinsics
opt.runtime.complete-domain-largeint-lanes
opt.proof.guaranteed-representation-proofs
```

extend the same substrate.

### Post-emission dispatch-elision layer

```text
opt.bytecode.cfg-transform-safety + opt.runtime.safepoint-polling-fast-path
-> opt.bytecode.runtime-input-quickening / opt.bytecode.predicate-branch-fusion
```

### Protocol/micro-run expansion

opt.runtime.protocol-kernel-specialization is profile/witness-architecture gated.

opt.runtime.intrinsic-micro-runs remains optional and evidence-gated.
