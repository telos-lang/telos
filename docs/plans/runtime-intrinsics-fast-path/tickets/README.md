# Runtime intrinsic fast-path ticket index

Status: **RATIFIED IMPLEMENTATION TICKET SET**

Tickets are implementation slices, not independent semantic authorities. Every ticket inherits the ratified contracts in the parent directory, especially:

- [../ARCHITECTURE.md](../ARCHITECTURE.md)
- [../DECISIONS.md](../DECISIONS.md)
- [../DATA-MODEL.md](../DATA-MODEL.md)
- [../SEMANTIC-AUTHORITY.md](../SEMANTIC-AUTHORITY.md)
- [../BYTECODE-CONTRACT.md](../BYTECODE-CONTRACT.md)
- [../ARTIFACT-CONTRACT.md](../ARTIFACT-CONTRACT.md)
- [../LOWERING-CFG.md](../LOWERING-CFG.md)
- [../KERNEL-FACTORIZATION.md](../KERNEL-FACTORIZATION.md)
- [../VERIFICATION.md](../VERIFICATION.md)

If a ticket conflicts with a ratified parent specification, the parent specification governs and the ticket must be corrected before implementation.

---

## Ticket register

| ID | Work | Priority | Main exit |
|---|---|---:|---|
| [RIF-001](RIF-001-runtime-intrinsic-identity-and-proof.md) | operation vocabulary, native metadata, trusted descriptor, exact semantic proof | P0 | exact `NumberMul` site publishes guarded fast-shape proof |
| [RIF-002](RIF-002-bytecode-and-vm-execution.md) | executable proof, compact resolved executor, bytecodes, stack-resident VM execution | P0 | hand-built hit executes kernel with zero dispatch/activation; miss preserves stack |
| [RIF-003](RIF-003-numeric-int-float-fast-paths.md) | canonical Int/Float kernels and numeric rollout | P0 | `NumberMul` forcing slice accepted, then Int/Float families |
| [RIF-004](RIF-004-immediate-value-fast-paths.md) | Bool/Char/Option immediate operations | P1 | immediate operations execute zero-allocation through common RIF substrate |
| [RIF-005](RIF-005-structural-stdlib-fast-paths.md) | String/collection read-only structural kernels | P1 | raw structural reads skip lookup/activation with exact storage semantics |
| [RIF-006](RIF-006-source-wrapper-intrinsics.md) | durable source-wrapper certificates | P1–P2 | one canonical wrapper eliminates both source and delegated native activation |
| [RIF-007](RIF-007-protocol-kernel-specialization.md) | iterator/hash/equality witness specialization | P2 | exact witness kernels remove repeated protocol dispatch |
| [RIF-008](RIF-008-artifact-validation-and-parity.md) | portable proof, formal admission, source-free parity | P0 cross-cutting | first intrinsic survives capture/load without source; forged authority rejected |
| [RIF-009](RIF-009-scratch-free-hot-lowering.md) | deferred cold fallback and scratch-free bilateral hit CFG | P0 | successful `NumberMul` hit executes zero scratch/candidate machinery |
| [RIF-010](RIF-010-selected-call-intrinsic-lowering.md) | generic selected-call RIF lowering | P1 | comparisons/unary/structural calls use one selected-call intrinsic hook |
| [RIF-011](RIF-011-runtime-input-quickening.md) | runtime local/constant input plans | P1 | producer dispatches removed without portable opcode growth |
| [RIF-012](RIF-012-predicate-branch-fusion.md) | predicate + conditional branch runtime fusion | P1 | compare/predicate branches without transient Telos Bool or branch-op dispatch |
| [RIF-013](RIF-013-complete-domain-largeint-lanes.md) | complete-domain Int/LargeInt semantic slow lanes | P1–P2 | covered LargeInt/mixed Int operations stay inside intrinsic authority |
| [RIF-014](RIF-014-intrinsic-micro-runs.md) | short runtime-only intrinsic micro-runs | P2–P3 deferred | multiple validated nonallocating operations amortize one dispatch when justified |

---

## Dependency spine

The baseline implementation dependency chain is:

```text
RIF-001
  ↓
RIF-002
  ↓
RIF-008
  ↓
RIF-009
  ↓
RIF-003 forcing acceptance
  ↓
RIF-010
  ├─→ RIF-004
  ├─→ RIF-005
  ├─→ RIF-006
  └─→ RIF-012

accepted scalar substrate
  ├─→ RIF-011
  ├─→ RIF-013
  └─→ RIF-007

RIF-011 + RIF-012 + RTO-008
  ↓
RIF-014 only if dispatch remains material
```

RIF-003 kernel factoring begins after RIF-002, but its **source-level forcing acceptance** depends on RIF-008 and RIF-009.

---

## P0 forcing campaign

The first complete campaign is deliberately narrow:

```text
RIF-001
  operation identity
  native NumberMul mapping
  semantic exact-callable proof

RIF-002
  executable proof
  IntMulI64 resolved executor
  TryRuntimeIntrinsic / RuntimeIntrinsic
  stack-resident VM execution

RIF-003A
  canonical int_mul_i64 kernel
  i128 overflow normalization

RIF-008
  portable site + opcodes
  formal admission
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

Avoid a single mega-PR.

A practical sequence is:

### PR A — identity and semantic authority

```text
RIF-001
```

No bytecode/schema changes.

### PR B — canonical forcing kernel + executable runtime substrate

```text
RIF-002
RIF-003 Phase A kernel factoring
```

Hand-built VM tests; source compiler path may still be disabled.

### PR C — portable persistence and formal admission

```text
RIF-008 baseline
```

Expected compatibility increment from landing-time HEAD.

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

### PR G onward — measured expansion

```text
RIF-004 / RIF-005
RIF-011 / RIF-012
RIF-006
RIF-013
RIF-007
RIF-014 only if justified
```

Grouping may be adjusted for buildability, but semantic proof, artifact admission, and scratch-free hot-path acceptance must not be collapsed into an unreviewable broad change.

---

## Cross-cutting acceptance requirements

Every ticket that adds an operation/executor must inherit:

### Semantic

- exact callable or explicitly certified authority;
- no selector inference;
- no activation semantics silently skipped;
- canonical generic-path oracle.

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

### Performance

- structural counters in instrumented build;
- timing in counter-free release build;
- interpreter-layout controls for opcode-bearing changes;
- whole-program regressions considered, not only microbenchmarks.

---

## Explicitly deferred/not yet ticketed as baseline work

### Mutation intrinsics

Do not create a mutation implementation ticket until heap accounting/write-barrier/rooting/resource contracts are ratified. RIF-005 records the blockers.

### Two-live-candidate bilateral intrinsic selection

Not part of baseline. It requires a separate semantic design for preference/override/private-decline behavior.

### Speculative current-world intrinsic authority

Not part of baseline. Exact-callable authority is sufficient for the first architecture.

These should not leak into P0/P1 implementation as “small follow-ups.”

---

## Completion definition

The core RIF program is implementation-complete when RIF-001, RIF-002, RIF-003 core numeric scope, RIF-008, RIF-009, and RIF-010 are accepted with their verification gates.

RIF-004/RIF-005/RIF-006/RIF-007/RIF-011/RIF-012/RIF-013 are catalog/performance expansion on the same substrate.

RIF-014 remains optional and evidence-gated.
