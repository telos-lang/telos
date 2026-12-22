# Runtime intrinsic fast-path milestones

Status: **RATIFIED / RE-AUDITED IMPLEMENTATION MILESTONES**

Milestones are acceptance gates, not calendar estimates. A later milestone may begin in code only when doing so does not weaken an earlier semantic/artifact invariant.

The first forcing operation is already decided: **`NumberMul` on guarded immediate Int × immediate Int**.

## Current status summary (2026-12-07)

| Milestone | State | Notes |
|---|---|---|
| M0–M5 | Complete | Baseline, vocabulary, semantic authority, executor, V37/V38 artifact admission, scratch-free lowering |
| M6 | Acceptance open | Forcing-slice code complete; blocked on quiet-host + exact historical bundle timing |
| M7–M8 | Implemented | Int, Float, Bool, Char, Option lanes implemented and source-free tested |
| M9 | Implemented / perf open | opt.bytecode.cfg-transform-safety complete; opt.runtime.safepoint-polling-fast-path core + `intrinsic_batching_allowed()` pass structural/correctness gates; latency/perf open |
| M10 | Implemented / perf open | opt.bytecode.runtime-input-quickening and opt.bytecode.predicate-branch-fusion overlays pass structural/source-free gates; release perf open |
| M11 | Partial | `CanonicalDomain` + checked-entry unary zero-guard slice pass; general operand provenance and quiet timing open |
| M12–M13 | Implemented | Structural reads/indexing and V38 certified wrapper elision (`Bytes.size` + generic collection `size`) pass source-free tests |
| M14 | Implemented / perf open | Complete-domain Int/LargeInt add/sub/mul and comparisons pass correctness/source-free tests; release perf open |
| M15–M16 | Deferred | Protocol kernels (opt.runtime.protocol-kernel-specialization) and micro-runs (opt.runtime.intrinsic-micro-runs) remain gated on post-quickening profiling |

---

## M0 — Live baseline and reservation audit

### Scope

Re-read implementation-time HEAD before code changes.

Record:

```text
Bytecode::VARIANTS
size_of::<Bytecode>()
highest portable opcode tag
portable bytecode ABI
latest executable schema
NumberMul call/activation attribution
current bilateral lowering shape
current interpreter-loop common prefix
```

At the specification audit baseline:

```text
Bytecode::VARIANTS      = 156
bytecode size           = 8 bytes
portable max tag        = 156
portable ABI            = V18
executable schema       = V36
```

### Exit gate

The implementation branch records the actual next free compatibility values. No ticket hard-codes stale historical reservations.

---

## M1 — Common operation vocabulary and native mapping

Tickets: **[opt.proof.runtime-intrinsic-identity-and-proof](../../../../tasks/closed/opt.proof.runtime-intrinsic-identity-and-proof.md)**

### Deliver

- `RuntimeIntrinsicOperation`;
- physical fast-shape vocabulary;
- `Guarded` / `Guaranteed`;
- coverage;
- trusted execution-contract descriptors;
- native `runtime_intrinsic` metadata;
- exact `NumberMul` typed-arm annotation;
- native catalog fingerprint participation;
- canonical exact-callable registry.

### Exit gate

The exact canonical `NumberMul` typed native arm maps deterministically to `NumberMul` without selector inference.

No bytecode changes yet.

---

## M2 — Semantic authority publication

Tickets: **[opt.proof.runtime-intrinsic-identity-and-proof](../../../../tasks/closed/opt.proof.runtime-intrinsic-identity-and-proof.md)**

### Deliver

- rich `RuntimeIntrinsicSiteKey`;
- `RuntimeIntrinsicLoweringSpec`;
- `ModuleLoweringSemantics.runtime_intrinsics`;
- exact-callable bilateral eligibility;
- negative gates for virtual/residual/two-candidate/boundary/environment cases.

### Exit gate

One canonical one-orientation Int multiplication source site publishes:

```text
NumberMul
ExactCallable
Guarded(ImmediateIntImmediateInt)
FastShapeOnly
exact orientation
exact typed native key
```

while all hostile/ineligible semantic cases publish no RIF row.

---

## M3 — Canonical forcing kernel and pre-bytecode executor core

Tickets: **[opt.runtime.numeric-int-float-fast-paths](../../../../tasks/open/opt.runtime.numeric-int-float-fast-paths.md) Phase A**, partial **[opt.bytecode.bytecode-and-vm-execution](../../../../tasks/closed/opt.bytecode.bytecode-and-vm-execution.md)**

### Deliver

- `int_mul_i64_kernel`;
- exact i128 overflow result normalization;
- ordinary primitive reuse;
- runtime executor enum/type;
- compact resolved-site type;
- stack-execution helper logic that can be unit tested without yet requiring the full portable bytecode surface.

### Exit gate

Direct kernel/executor tests prove:

- ordinary multiplication parity;
- zero allocation when result remains immediate;
- overflow stays in canonical integer semantics;
- no temporary Telos LargeInt operands are introduced.

### Buildability rule

Do **not** require an independently mergeable commit that adds new exhaustive `Bytecode`/`ExecutableSemanticPool` variants while artifact conversion is still unaware of them.

Those surfaces land atomically at M4.

---

## M4 — Atomic executable bytecode + portable artifact/admission substrate

Tickets: **[opt.bytecode.bytecode-and-vm-execution](../../../../tasks/closed/opt.bytecode.bytecode-and-vm-execution.md) bytecode/pool surface + [opt.artifact.artifact-validation-and-parity](../../../../tasks/closed/opt.artifact.artifact-validation-and-parity.md)**

### Why atomic

Current live artifact code exhaustively matches:

- `Bytecode`;
- `ExecutableSemanticPool`;
- portable operand domains.

Therefore introducing RIF instructions/pool rows without artifact plumbing is not a clean independent buildable seam.

### Deliver

- executable RIF cold proof row;
- compact resolved runtime table;
- `TryRuntimeIntrinsic`;
- `RuntimeIntrinsic`;
- bytecode names/indices/variant count;
- 8-byte invariant;
- next portable tags/ABI;
- next executable schema;
- portable RIF semantic rows;
- instruction conversions;
- formal site/instruction admission;
- materialization;
- source-free codec round trip;
- hostile artifact rejection.

### Exit gate

A hand-built/source-captured `NumberMul` RIF can:

```text
encode
-> remove source dependency
-> decode
-> admit
-> materialize IntMulI64
-> hit/miss correctly
```

with malformed authority rejected before execution.

---

## M5 — Scratch-free source lowering

Tickets: **[opt.bytecode.scratch-free-hot-lowering](../../../../tasks/closed/opt.bytecode.scratch-free-hot-lowering.md)**

### Deliver

- per-function deferred cold fallback records;
- cold-block flush before function-state finalization/fusion;
- historical local-depth capture;
- low-level deferred scratch emission that does not mutate lexical `locals`/`num_locals`;
- correct `max_slots` accounting;
- stack-resident hot operand evaluation;
- cold reuse of existing bilateral candidate machinery;
- dispatch-world/upvalue correctness.

### Exit gate

Successful source-level `NumberMul` hit executes zero:

```text
ReserveScratchLocal
ReleaseScratchLocal
bilateral preservation SetLocal/Pop
bilateral reload GetLocal
BilateralPreferReflected
ArmBilateralCandidate
TryInvokeExact
native activation
```

A representation miss executes the unchanged generic bilateral semantics and rejoins correctly.

---

## M6 — NumberMul forcing acceptance

Tickets: **[opt.runtime.numeric-int-float-fast-paths](../../../../tasks/open/opt.runtime.numeric-int-float-fast-paths.md) forcing gate**

### Required gates

- semantic differential PASS;
- source-free artifact parity PASS;
- cold fallback/local/upvalue/world tests PASS;
- zero-allocation small result PASS;
- overflow promotion parity PASS;
- structural zero-count assertions PASS;
- release timing measured with layout controls;
- Ecom fiscal/pricing regression controls.

### Exit gate

The first RIF slice is demonstrably correct and removes the intended structural work.

No broad catalog expansion before this milestone.

---

## M7 — Immediate Int family and ordinary selected-call generalization

Tickets: **[opt.runtime.numeric-int-float-fast-paths](../../../../tasks/open/opt.runtime.numeric-int-float-fast-paths.md)**, **[opt.call.selected-call-intrinsic-lowering](../../../../tasks/closed/opt.call.selected-call-intrinsic-lowering.md)**

### Deliver

- Int add/sub/mul;
- Int relational predicates;
- compare where result semantics are proven;
- one common selected-call RIF compiler hook;
- ordinary comparison/unary/raw-structural call support;
- conditional selected-call cold fallback.

### Exit gate

RIF is no longer bilateral-syntax-specific.

At least:

```text
one bilateral arithmetic call
one ordinary comparison
one unary canonical call
one raw structural call
```

use the same semantic/executable substrate.

---

## M8 — Guarded Float and immediate-value expansion

Tickets: **[opt.runtime.numeric-int-float-fast-paths](../../../../tasks/open/opt.runtime.numeric-int-float-fast-paths.md)**, **[opt.runtime.immediate-value-fast-paths](../../../../tasks/closed/opt.runtime.immediate-value-fast-paths.md)**

### Deliver

- guarded Float arithmetic/comparisons;
- Float predicates;
- BoolNot;
- Char code point/predicates;
- Option isSome/isNone representation-safe paths.

### Rule

Until opt.proof.guaranteed-representation-proofs publishes a durable physical representation guarantee, use `Guarded`.

Do not infer `Guaranteed` locally merely from semantic type spelling.

### Exit gate

All ordinary immediate lanes are source-free portable, exact-callable authorized, and zero-allocation where specified.

---

## M9 — Post-emission CFG safety and execution-control batching prerequisite

Tickets: **[opt.bytecode.cfg-transform-safety](../../../../tasks/closed/opt.bytecode.cfg-transform-safety.md)** plus **[opt.runtime.safepoint-polling-fast-path](../../../../tasks/open/opt.runtime.safepoint-polling-fast-path.md)** execution-control contract

### Deliver opt.bytecode.cfg-transform-safety

- complete in-memory relative branch inventory;
- `TryInvokeExact`, `JumpIfUnsupported`, `ArmBilateralCandidate`, RIF miss branches, and every other current branch represented;
- transformation-safe branch target API;
- post-emission side-table/provenance barriers;
- existing `fuse_superinstructions` migrated to the complete inventory.

### Deliver/consume opt.runtime.safepoint-polling-fast-path contract

Establish when multiple logical bytecodes may physically execute without returning through the main loop's per-op:

```text
check_execution_control
service_gc_safepoint
```

boundary.

### Exit gate

RIF may safely begin physically eliding producer/consumer opcode dispatches without changing CFG reachability or execution-control semantics.

---

## M10 — Producer quickening and predicate/branch fusion

Tickets: **[opt.bytecode.runtime-input-quickening](../../../../tasks/open/opt.bytecode.runtime-input-quickening.md)**, **[opt.bytecode.predicate-branch-fusion](../../../../tasks/open/opt.bytecode.predicate-branch-fusion.md)**

Depends on: **M9**

### Deliver

- local/local and local/constant input plans;
- exact miss-stack reconstruction;
- compare/predicate + branch fused plans;
- no transient Bool on fused hit;
- debugger/tracing fallback;
- no portable opcode explosion.

### Exit gate

Representative loops retire fewer physical VM dispatches with:

- exact logical behavior;
- no skipped independent branch target;
- legal execution-control cadence;
- source/debug parity.

---

## M11 — Guaranteed representation proofs

Tickets: **[opt.proof.guaranteed-representation-proofs](../../../../tasks/open/opt.proof.guaranteed-representation-proofs.md)**

### Deliver

A formally admissible physical representation guarantee system using the first basis:

```text
Guaranteed {
  shape,
  basis: CanonicalDomain
}
```

The trusted exact callable/operation domain must prove that every legal value has the requested physical representation.

Initial candidates are validated canonical Float/Bool/Char domains. Int is explicitly excluded from canonical-immediate guarantees because LargeInt is legal.

Producer/range/dataflow guarantees are deferred until a separate stable evidence/certificate format exists.

### Exit gate

At least one measured hot site lowers from guarded:

```text
TryRuntimeIntrinsic
```

to unconditional:

```text
RuntimeIntrinsic
```

with zero release-mode representation eligibility checks and a durable source-free proof.

---

## M12 — Structural read intrinsics

Tickets: **[opt.data.structural-stdlib-fast-paths](../../../../tasks/closed/opt.data.structural-stdlib-fast-paths.md)**

### Deliver

Priority:

```text
collection/String lengths
indexed reads
tuple/data projections where not already stronger dedicated bytecode
String raw equality/hash/read operations
```

Mutation remains excluded.

### Exit gate

Nonallocating read paths skip lookup/activation and allocate zero while preserving exact bounds/UTF-8/Option semantics.

---

## M13 — Certified source wrappers

Tickets: **[opt.runtime.source-wrapper-intrinsics](../../../../tasks/closed/opt.runtime.source-wrapper-intrinsics.md)**

### Deliver

- stable wrapper certificate;
- semantic/body digest;
- delegated exact callable/operation;
- normalization versions;
- source-free artifact validation;
- first measured trivial wrapper.

### Exit gate

One public canonical wrapper eliminates both source-wrapper and delegated native activation, and a behavior-relevant body edit invalidates authority.

---

## M14 — Complete-domain Int / LargeInt lanes

Tickets: **[opt.runtime.complete-domain-largeint-lanes](../../../../tasks/open/opt.runtime.complete-domain-largeint-lanes.md)**

### Deliver

For measured canonical Int operations:

```text
Immediate × LargeInt
LargeInt × Immediate
LargeInt × LargeInt
```

remain under intrinsic authority.

Borrow existing LargeInt operands.

### Exit gate

Covered legal Int values no longer redispatch generically on representation mismatch, while the common immediate path does not materially regress.

---

## M15 — Protocol kernel specialization

Tickets: **[opt.runtime.protocol-kernel-specialization](../../../../tasks/open/opt.runtime.protocol-kernel-specialization.md)**

Depends on exact conformance/witness target architecture and post-scalar profiling.

### Deliver

Measured exact witness specializations for:

- Range/iterator advancement;
- equality/hash inside Map/Set or equivalent hot protocols.

### Exit gate

Per-element/per-probe protocol activation is removed under formally reconstructed exact witness authority.

---

## M16 — Micro-run review, not automatic implementation

Tickets: **[opt.runtime.intrinsic-micro-runs](../../../../tasks/planned/opt.runtime.intrinsic-micro-runs.md)**

Depends on:

- opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion accepted;
- opt.runtime.safepoint-polling-fast-path accepted;
- profiling showing remaining interpreter dispatch is still material.

### Decision gate

If dispatch is no longer a material bottleneck, close/defer opt.runtime.intrinsic-micro-runs without implementation.

If justified, implement bounded nonallocating/nonreentrant runtime-only micro-runs with exact service/bailout/debug semantics.

---

# Deferred program — mutation intrinsics

No implementation milestone is assigned until heap mutation contracts are ratified for:

```text
live-byte accounting
GC/write barriers
rooting
resource limits
alias/version semantics
```

Mutation does not enter the RIF schedule merely because read-only structural intrinsics succeed.

---

# Program completion definitions

## Core RIF complete

Requires:

```text
M0–M8
plus source-free artifact/security verification
```

This establishes the reusable scalar intrinsic substrate and first operation families.

## Dispatch-elision layer complete

Requires:

```text
M9–M10
```

only after shared execution-control legality is settled.

## Advanced representation/domain expansion

```text
M11–M15
```

is measured follow-on work on the stable substrate.

M16 remains optional/evidence-gated.
