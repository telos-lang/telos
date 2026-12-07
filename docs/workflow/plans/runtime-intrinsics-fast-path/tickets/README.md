# Runtime intrinsic fast-path ticket index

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

| ID | Work | Priority | Main exit |
|---|---|---:|---|
| [RIF-001](../../../workflow/tasks/closed/runtime-intrinsics-fast-path/RIF-001-runtime-intrinsic-identity-and-proof.md) | operation vocabulary, native metadata, trusted descriptor, exact semantic proof | P0 | exact `NumberMul` site publishes guarded fast-shape proof |
| [RIF-002](../../../workflow/tasks/closed/runtime-intrinsics-fast-path/RIF-002-bytecode-and-vm-execution.md) | executable proof, compact resolved executor, bytecodes, stack-resident VM execution | P0 | hand-built hit executes kernel with zero dispatch/activation; miss preserves stack |
| [RIF-003](../../../workflow/tasks/open/runtime-intrinsics-fast-path/RIF-003-numeric-int-float-fast-paths.md) | canonical Int/Float kernels and numeric rollout | P0 | `NumberMul` forcing slice accepted, then Int/Float families |
| [RIF-004](../../../workflow/tasks/closed/runtime-intrinsics-fast-path/RIF-004-immediate-value-fast-paths.md) | Bool/Char/Option immediate operations | P1 | immediate operations execute zero-allocation through common RIF substrate |
| [RIF-005](../../../workflow/tasks/closed/runtime-intrinsics-fast-path/RIF-005-structural-stdlib-fast-paths.md) | String/collection read-only structural kernels | P1 | raw structural reads skip lookup/activation with exact storage semantics |
| [RIF-006](../../../workflow/tasks/closed/runtime-intrinsics-fast-path/RIF-006-source-wrapper-intrinsics.md) | durable source-wrapper certificates | P1–P2 | one canonical wrapper eliminates both source and delegated native activation |
| [RIF-007](../../../workflow/tasks/open/runtime-intrinsics-fast-path/RIF-007-protocol-kernel-specialization.md) | iterator/hash/equality witness specialization | P2 | exact witness kernels remove repeated protocol dispatch |
| [RIF-008](../../../workflow/tasks/closed/runtime-intrinsics-fast-path/RIF-008-artifact-validation-and-parity.md) | portable proof, formal admission, source-free parity | P0 cross-cutting | first intrinsic survives capture/load without source; forged authority rejected |
| [RIF-009](../../../workflow/tasks/closed/runtime-intrinsics-fast-path/RIF-009-scratch-free-hot-lowering.md) | deferred cold fallback and scratch-free bilateral hit CFG | P0 | successful `NumberMul` hit executes zero scratch/candidate machinery |
| [RIF-010](../../../workflow/tasks/closed/runtime-intrinsics-fast-path/RIF-010-selected-call-intrinsic-lowering.md) | generic selected-call RIF lowering | P1 | comparisons/unary/structural calls use one selected-call intrinsic hook |
| [RIF-011](../../../workflow/tasks/open/runtime-intrinsics-fast-path/RIF-011-runtime-input-quickening.md) | runtime local/constant input plans | P1 | producer dispatches removed under CFG + execution-control legality |
| [RIF-012](../../../workflow/tasks/open/runtime-intrinsics-fast-path/RIF-012-predicate-branch-fusion.md) | predicate + conditional branch runtime fusion | P1 | compare/predicate branches without transient Bool under CFG + service-cadence legality |
| [RIF-013](../../../workflow/tasks/open/runtime-intrinsics-fast-path/RIF-013-complete-domain-largeint-lanes.md) | complete-domain Int/LargeInt semantic slow lanes | P1–P2 | covered LargeInt/mixed Int operations stay inside intrinsic authority |
| [RIF-014](../../../workflow/tasks/open/runtime-intrinsics-fast-path/RIF-014-intrinsic-micro-runs.md) | short runtime-only intrinsic micro-runs | P2–P3 deferred | multiple validated nonallocating operations amortize one dispatch when justified |
| [RIF-015](../../../workflow/tasks/closed/runtime-intrinsics-fast-path/RIF-015-cfg-transform-safety.md) | complete branch inventory and post-emission transform safety | P1 correctness prerequisite | no transform can skip an independently reachable instruction |
| [RIF-016](../../../workflow/tasks/open/runtime-intrinsics-fast-path/RIF-016-guaranteed-representation-proofs.md) | formally admissible canonical-domain representation guarantees | P1–P2 | one canonical domain uses `RuntimeIntrinsic` with zero representation guard |

---

## Corrected dependency spine

The **forcing/core substrate** is:

```text
RIF-001
   │
   ├──────────────┐
   ▼              ▼
RIF-002 helpers   RIF-003A canonical NumberMul kernel
   │              │
   └──────┬───────┘
          ▼
RIF-002 bytecode/pool surface
+ RIF-008 artifact/admission
      (atomic landing seam)
          ▼
       RIF-009
          ▼
NumberMul forcing acceptance
          ▼
       RIF-010
```

After the guarded scalar substrate is accepted:

```text
RIF-010
  ├─→ RIF-004 immediate values
  ├─→ RIF-005 structural reads
  ├─→ RIF-006 certified wrappers
  ├─→ RIF-013 complete-domain Int
  ├─→ RIF-016 guaranteed representation proofs
  └─→ RIF-007 protocol specialization (after witness architecture/profile)
```

Dispatch-eliding runtime transformations have an additional correctness spine:

```text
RIF-002 + stable bytecode
        ↓
     RIF-015
        +
      RTO-008
        ↓
   ┌────┴────┐
   ▼         ▼
RIF-011   RIF-012
   └────┬────┘
        + RTO-008
        ↓
RIF-014 only if remaining dispatch is still material
```

### Why RTO-008 is a dependency for RIF-011/012

The live VM currently executes:

```text
check_execution_control
service_gc_safepoint
```

before every opcode.

Physically skipping `GetLocal`/`Constant`/branch bytecodes therefore changes service cadence. RIF-011/RIF-012 may not enable that physical elision until the shared runtime has a legal batching contract.

### Why RIF-015 is a dependency

The live `Chunk::branch_targets()` inventory is incomplete for all current conditional branches. RIF-015 repairs that substrate before any optimizer relies on “not a branch target” to skip an instruction.

---

## P0 forcing campaign

The first complete campaign remains deliberately narrow:

```text
RIF-001
  operation identity
  native NumberMul mapping
  semantic exact-callable proof

RIF-003A
  canonical int_mul_i64 kernel
  i128 overflow normalization

RIF-002 preparatory runtime work
  cold/hot site types
  IntMulI64 executor helper
  stack-resident hit/miss logic

ATOMIC RIF-002 + RIF-008 landing
  executable proof/pool surface
  TryRuntimeIntrinsic / RuntimeIntrinsic
  next portable tags/ABI/schema
  capture/admission/materialization
  source-free parity

RIF-009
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
RIF-001
```

No bytecode/schema changes.

### PR B — forcing kernel and pre-surface runtime helpers

```text
RIF-003 Phase A kernel factoring
RIF-002 compact executor/helper types that do not yet add unsupported
Bytecode/ExecutableSemanticPool variants
```

Direct kernel/runtime helper tests.

### PR C — atomic executable + portable surface

```text
RIF-002:
  executable semantic proof/pool surface
  TryRuntimeIntrinsic / RuntimeIntrinsic
  VM dispatch integration

RIF-008:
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
RIF-009
```

First source-level `NumberMul` end-to-end path.

### PR E — forcing measurements and Int family expansion

```text
RIF-003 remaining immediate Int arithmetic/comparisons
```

Only after forcing gate.

### PR F — generic selected-call integration

```text
RIF-010
```

Unlock unary/predicate/structural/wrapper families.

### PR G — scalar catalog expansion

Measured combinations of:

```text
RIF-004
RIF-005
RIF-013
RIF-016
RIF-006
RIF-007
```

Do not bundle unrelated semantic families merely because they share the RIF executor.

### PR H — transform-safety substrate

```text
RIF-015
```

This can land independently and also repairs the existing superinstruction branch-target blind spot.

### PR I — dispatch-elision optimizations

Only after RIF-015 + RTO-008:

```text
RIF-011
RIF-012
```

They may land separately.

### PR J — optional micro-runs

```text
RIF-014
```

Only if post-RIF-011/012 profiling justifies another execution layer.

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
- `Guaranteed` only through RIF-016's formally admissible `CanonicalDomain` basis (or a later separately ratified evidence basis);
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

- complete independent-entry/branch barrier from RIF-015;
- no physical dispatch skipping outside the RTO-008 service-cadence contract;
- no portable opcode explosion.

### Performance

- structural counters in instrumented build;
- timing in counter-free release build;
- interpreter-layout controls for opcode-bearing changes;
- whole-program regressions considered, not only microbenchmarks.

---

## Explicitly deferred work

### Mutation intrinsics

Do not create a mutation implementation ticket until heap accounting/write-barrier/rooting/resource contracts are ratified. RIF-005 records the blockers.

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
RIF-001
RIF-002
RIF-003 core guarded numeric scope
RIF-008
RIF-009
RIF-010
```

are accepted with their verification gates.

### Advanced scalar/domain expansion

```text
RIF-004
RIF-005
RIF-006
RIF-013
RIF-016
```

extend the same substrate.

### Post-emission dispatch-elision layer

```text
RIF-015 + RTO-008
-> RIF-011 / RIF-012
```

### Protocol/micro-run expansion

RIF-007 is profile/witness-architecture gated.

RIF-014 remains optional and evidence-gated.
