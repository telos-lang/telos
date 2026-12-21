# Runtime intrinsic fast-path plan

Status: **CORE SUBSTRATE, WRAPPER ELISION, QUICKENING/FUSION, AND CHECKED-ENTRY UNARY ZERO-GUARD IMPLEMENTED (STRUCTURALLY VERIFIED) — M6 historical timing and M10/M11/opt.runtime.safepoint-polling-fast-path release performance acceptance remain open**

Branch: `feat/const-data`  
Source implementation baseline audited: `7c441349ce9c4c81d30d71b4e1709cce09626744`  
Primary parent plans: [runtime-opt](../execution/README.md), [optimization](../../program/README.md)

See [M6 evidence](M6-EVIDENCE.md) for measured results and remaining acceptance gates.

The planning documents in this folder now define the implementation target. Where an older ticket/detail conflicts with a ratified architecture/data/bytecode/lowering document, the ratified document governs until that ticket is rewritten.

---

## Mission

Make compiler-proven canonical operations execute as compact VM operations instead of replaying:

- selector dispatch;
- bilateral probing;
- method lookup;
- `MethodObject` selection;
- source/native callable activation;
- native argument ABI construction;
- trivial standard-library wrapper frames;
- scratch preservation that exists only for generic fallback.

The optimization is proof-directed:

```text
semantic analysis
  -> exact selected callable
  -> runtime-intrinsic authority
  -> representation proof
  -> portable proof
  -> formal artifact admission
  -> compact resolved executor
  -> direct canonical kernel
```

The VM never infers intrinsic semantics from selector text.

---

## Governing architecture

A runtime intrinsic is:

> A pre-authorized, pre-resolved execution plan for a canonical Telos operation, operating directly on runtime values without replaying method dispatch or callable activation.

The optimization hierarchy is:

```text
compile-time evaluation
  > virtualization / scalar replacement
  > unguarded runtime intrinsic
  > guarded runtime intrinsic
  > intrinsic semantic slow lane
  > exact selected direct call
  > generic Telos dispatch
```

Semantic proof is performed once.

Artifact authority is validated once.

Runtime guarding checks only physical representation when needed.

---

## Hot-path target

For a successful scalar intrinsic:

```text
operand acquisition
  -> minimal representation guard, if Guarded
  -> machine/storage kernel
  -> result publication
```

The hit path must perform zero:

- `Value::class()` for scalar eligibility;
- selector decode/intern;
- inline-cache probe;
- hierarchy/method lookup;
- `MethodObject` lookup;
- source call-frame creation;
- native activation/context;
- `InvocationLayout`;
- `ArgumentView`;
- argument `Vec`;
- bilateral scratch reserve/release;
- bilateral candidate setup;
- unintended heap allocation.

---

## Guard model

Runtime representation proof is explicit:

```rust
RuntimeRepresentationProof::Guarded(shape)
RuntimeRepresentationProof::Guaranteed {
    shape,
    basis: CanonicalDomain,
}
```

For guarded immediate Int binary execution, the minimum runtime test is equivalent to:

```text
lhs raw immediate Int
AND
rhs raw immediate Int
```

The implementation targets one common predicted miss branch.

For `Guaranteed` sites, release execution performs zero representation eligibility checks.

---

## Bytecode model

The portable instruction surface is deliberately small:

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

`TryRuntimeIntrinsic` performs guard + kernel in one VM dispatch.

On hit:

```text
pop operands
push result
fall through
```

On genuine miss:

```text
stack unchanged
branch to cold fallback
```

`RuntimeIntrinsic` has no normal miss edge.

Operation-specific forms such as `GuardedAdd` or `IntAddLocalLocal` are materialized runtime executor/input-plan identities, not permanent portable opcodes.

---

## Scratch-free bilateral target

Current bilateral lowering reserves scratch before evaluating operands.

RIF replaces the successful path with:

```text
compile lhs
compile rhs
TryRuntimeIntrinsic miss -> deferred cold block
hot continuation
```

Only the cold block performs:

```text
ReserveScratchLocal
operand spill
existing bilateral candidate machinery
ReleaseScratchLocal
```

Therefore a successful arithmetic intrinsic no longer pays dynamic scratch insertion/removal or open-upvalue relocation.

---

## Semantic slow lanes

Representation fast-lane failure is not automatically generic redispatch.

The mature numeric target is:

```text
canonical Int operation
  immediate/immediate
      -> i64 fast lane
  LargeInt/mixed
      -> intrinsic semantic slow lane
  outside intrinsic semantic coverage
      -> generic fallback
```

Coverage is explicit:

```rust
RuntimeIntrinsicCoverage::FastShapeOnly
RuntimeIntrinsicCoverage::CompleteSemanticDomain
```

Overflow of immediate Int arithmetic is always a semantic slow path, never a dispatch miss.

---

## Allocation target

Zero-allocation ordinary successful lanes include:

- immediate Int arithmetic without promotion;
- Int comparisons;
- Float arithmetic/predicates;
- Bool/Char immediate operations;
- collection length;
- String byte count/raw equality;
- immediate-result hashes;
- tuple/data projection;
- Option-producing indexed reads.

Allocation is allowed only when the semantic result requires heap representation, such as LargeInt promotion or new String construction.

---

## Current compatibility baseline

At the audited source baseline:

```text
Bytecode::VARIANTS             = 156
size_of::<Bytecode>()          = 8 bytes
highest portable opcode tag    = 156
portable bytecode ABI          = V18
latest executable schema       = V36
```

If unchanged at implementation landing, the expected RIF compatibility increments are:

```text
EXECUTABLE_SCHEMA_V37
PORTABLE_BYTECODE_ABI_V19
portable tags 157 / 158
```

These are implementation-time reservations only. Re-read the live branch immediately before landing and append the next free versions/tags if concurrent work has advanced them.

---

## Why this is a separate plan

opt.runtime.numeric-operator-specialization is the narrow numeric forcing slice.

RIF owns the reusable architecture required to extend the same structural win to:

- Int arithmetic/comparisons;
- Float arithmetic/predicates;
- Bool/Char immediate operations;
- String/collection structural reads;
- certified trivial source wrappers;
- exact equality/hash witnesses;
- Range/iterator kernels;
- later complete-domain LargeInt execution.

opt.call.statically-selected-direct-invoke remains distinct: it skips target discovery but retains callable activation. RIF bypasses activation only where semantic proof authorizes direct canonical-kernel execution.

---

## Ratified program documents

| File | Normative purpose |
|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | end-to-end execution architecture and hot-path invariants |
| [DECISIONS.md](DECISIONS.md) | durable architectural rulings |
| [DATA-MODEL.md](DATA-MODEL.md) | registry/lowering/portable/executable/hot runtime structures |
| [BYTECODE-CONTRACT.md](BYTECODE-CONTRACT.md) | instruction, stack, CFG, guard and VM contract |
| [ARTIFACT-CONTRACT.md](ARTIFACT-CONTRACT.md) | next-schema persistence, admission and source-free materialization |
| [SEMANTIC-AUTHORITY.md](SEMANTIC-AUTHORITY.md) | exact-callable eligibility and negative gates |
| [LOWERING-CFG.md](LOWERING-CFG.md) | scratch-free hot lowering and deferred cold fallback |
| [KERNEL-FACTORIZATION.md](KERNEL-FACTORIZATION.md) | canonical shared kernels, overflow and allocation contracts |
| [INTRINSIC-CATALOG.md](INTRINSIC-CATALOG.md) | decided operation rollout order |
| [IMPLEMENTATION-SEQUENCE.md](IMPLEMENTATION-SEQUENCE.md) | patch phases and exit gates |
| [VERIFICATION.md](VERIFICATION.md) | semantic/artifact/structural/allocation/performance verification |
| [RISKS.md](RISKS.md) | failure modes and stop conditions |
| [SOURCE-MAP.md](SOURCE-MAP.md) | concrete source ownership map; must be refreshed during implementation |
| [MILESTONES.md](MILESTONES.md) | program milestone gates |
| [tickets/](tickets/README.md) | ratified implementation tickets and dependency spine |

---

## Implementation ticket register

| Ticket | Scope | Priority |
|---|---|---:|
| [opt.proof.runtime-intrinsic-identity-and-proof](../../../../tasks/closed/opt.proof.runtime-intrinsic-identity-and-proof.md) | operation identity, native metadata, semantic authority | P0 |
| [opt.bytecode.bytecode-and-vm-execution](../../../../tasks/closed/opt.bytecode.bytecode-and-vm-execution.md) | executable proof, compact executor, VM bytecodes | P0 |
| [opt.runtime.numeric-int-float-fast-paths](../../../../tasks/open/opt.runtime.numeric-int-float-fast-paths.md) | NumberMul forcing kernel, Int/Float numeric rollout | P0 |
| [opt.runtime.immediate-value-fast-paths](../../../../tasks/closed/opt.runtime.immediate-value-fast-paths.md) | Bool/Char/Option immediate operations | P1 |
| [opt.data.structural-stdlib-fast-paths](../../../../tasks/closed/opt.data.structural-stdlib-fast-paths.md) | read-only String/collection kernels | P1 |
| [opt.runtime.source-wrapper-intrinsics](../../../../tasks/closed/opt.runtime.source-wrapper-intrinsics.md) | certified source wrappers | P1–P2 |
| [opt.runtime.protocol-kernel-specialization](../../../../tasks/open/opt.runtime.protocol-kernel-specialization.md) | iterator/hash/equality witness kernels | P2 |
| [opt.artifact.artifact-validation-and-parity](../../../../tasks/closed/opt.artifact.artifact-validation-and-parity.md) | artifact persistence/formal admission/source-free parity | P0 cross-cutting |
| [opt.bytecode.scratch-free-hot-lowering](../../../../tasks/closed/opt.bytecode.scratch-free-hot-lowering.md) | deferred cold fallback; zero scratch on bilateral hit | P0 |
| [opt.call.selected-call-intrinsic-lowering](../../../../tasks/closed/opt.call.selected-call-intrinsic-lowering.md) | generic selected-call RIF lowering | P1 |
| [opt.bytecode.runtime-input-quickening](../../../../tasks/open/opt.bytecode.runtime-input-quickening.md) | local/constant runtime input quickening | P1 |
| [opt.bytecode.predicate-branch-fusion](../../../../tasks/open/opt.bytecode.predicate-branch-fusion.md) | predicate + branch runtime fusion | P1 |
| [opt.runtime.complete-domain-largeint-lanes](../../../../tasks/open/opt.runtime.complete-domain-largeint-lanes.md) | complete-domain Int/LargeInt slow lanes | P1–P2 |
| [opt.runtime.intrinsic-micro-runs](../../../../tasks/planned/opt.runtime.intrinsic-micro-runs.md) | short runtime-only intrinsic micro-runs | P2–P3 deferred |
| [opt.bytecode.cfg-transform-safety](../../../../tasks/closed/opt.bytecode.cfg-transform-safety.md) | complete branch inventory and post-emission transform safety | P1 correctness prerequisite |
| [opt.proof.guaranteed-representation-proofs](../../../../tasks/open/opt.proof.guaranteed-representation-proofs.md) | durable physical representation proofs / unconditional intrinsics | P1–P2 |

The dependency graph, atomic opt.bytecode.bytecode-and-vm-execution/opt.artifact.artifact-validation-and-parity landing seam, and recommended PR grouping are maintained in [tickets/README.md](tickets/README.md).

---

## Decided catalog order

```text
0. NumberMul forcing slice
1. Int + / - / *
2. Int < / <= / > / >= / compare
3. predicate + branch fusion
4. Float arithmetic/comparisons/predicates
5. Bool/Char immediate operations
6. collection/String lengths
7. indexed reads + allocation-free Option wrapping
8. String raw equality/hash/read-only structure
9. certified trivial source wrappers
10. complete-domain LargeInt lanes
11. Int bit kernels
12. equality/hash witnesses
13. Range/iterator kernels
14. richer numeric operations
15. transcendental math
16. mutation only after accounting/GC contracts
```

---

## First implementation campaign

```text
Phase 0
  re-audit live ABI/schema/bytecode/perf baseline

Phase 1–3
  operation vocabulary
  native metadata/registry
  semantic authority publication

Phase 4–7
  canonical NumberMul kernel
  compact executor helpers
  atomically land executable bytecode/pool surface with next-schema
  portable proof/admission/materialization
  TryRuntimeIntrinsic / RuntimeIntrinsic VM execution

Phase 8–9
  deferred cold blocks
  scratch-free bilateral compiler lowering

Phase 10
  forcing operation semantic/artifact/structural/performance gate

Phase 11–13
  Int + / - / *
  comparisons
  generic selected-call intrinsic hook

Phase 14+
  guarded Float / immediate / structural expansion
  opt.bytecode.cfg-transform-safety complete CFG transform safety
  opt.runtime.safepoint-polling-fast-path execution-control batching contract
  only then producer quickening / predicate-branch fusion
  opt.proof.guaranteed-representation-proofs guaranteed representation proofs
  wrappers, complete-domain LargeInt, and later protocol kernels
```

Do not expand the catalog before the forcing slice proves both semantic safety and real structural work removal.

---

## Acceptance summary

The first successful immediate Int intrinsic must demonstrate:

```text
semantic parity                   yes
source-free artifact parity       yes
class/method/selector lookup      zero
callable/native activation        zero
bilateral scratch on hit          zero
argument ABI construction         zero
heap allocation if result fits    zero
generic redispatch on overflow    zero
```

Performance is measured separately from structural counters and with interpreter-layout controls.

---

## Governing rule

> Prove semantics once. Validate artifacts once. Guard only physical representation when necessary. Execute directly on VM values. Stay inside intrinsic authority across semantic slow lanes. Allocate only when the semantic result requires it. Re-enter generic dispatch only when the intrinsic genuinely does not cover the operation.
