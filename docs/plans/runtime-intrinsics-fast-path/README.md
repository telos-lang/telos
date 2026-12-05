# Runtime intrinsic fast-path plan

Status: **PLANNED — implementation-grade architecture; implementation not started**  
Branch: `feat/const-data`  
Source audit refreshed against: `594637681fde50419da46848b87d3ffde8cc2a02`  
Primary parent plans: [runtime-opt](../runtime-opt/README.md), [optimization](../optimization/README.md)

## Mission

Make compiler-proven canonical operations execute as compact VM operations instead of replaying Telos selector dispatch, bilateral probing, MethodObject selection, Telos/native activation, and trivial standard-library wrapper frames.

The optimization is proof-directed:

```text
semantic checker proves exact callable/operation authority
  -> semantic lowering publishes RuntimeIntrinsicLoweringSpec
  -> compiler creates ExecutableRuntimeIntrinsicSite
  -> bytecode executes RuntimeIntrinsic/TryRuntimeIntrinsic
  -> canonical kernel helper performs the operation
  -> generic Telos path remains the fallback whenever the fast representation
     or runtime authority is not valid
```

The fast path is **not** a second standard library and is **not** inferred from selector text.

## Why this is a separate plan

RTO-003 was intentionally narrow: prove one Ecom-relevant Int operator optimization first. The same cost pattern applies to Float, bit operations, Char/Bool/Option tag operations, String/collection structural reads, and eventually exact iterator/hash/equality witnesses.

This plan owns the reusable substrate. RTO-003 remains the first numeric forcing slice.

## Current facts that constrain the design

The current branch already has:

- `BilateralDispatchPlan` with `CandidateBinding::{Exact, Virtual}`, entry/result/decline evidence, and validity dependencies;
- compiler bilateral lowering in `Compiler::compile_bilateral_binary` and `emit_bilateral_candidate`;
- `TryInvokeExact` with edge-specific stack transfer in executable validation;
- `ExecutableSemanticPool` as the in-memory semantic side table;
- `PortableSemanticPoolV1` plus source-free capture/materialization/validation;
- executable schema V32 and portable bytecode ABI V18;
- typed native primitive arms identified by `PrimitiveKey { owner, side, selector, arm }`;
- `NativeIntrinsicId { BoolAnd, BoolOr, BoolNot }`, which is semantic/native metadata and must remain distinct;
- native catalog fingerprints and executable native ABI digests;
- exact Number kernels in `telos-core/src/primitive/number.rs`;
- direct compiler-owned runtime operations such as `Same`, `RuntimeTypeOp`, `GetDataComponent`, and ADT/Data construction opcodes.

These foundations mean the feature should be added as a normal executable semantic product, not as a VM-only peephole.

## Corrected first bytecode design

The first draft used a separate guard instruction followed by an intrinsic instruction. That costs two interpreter dispatches on every hit and is the wrong default for very cheap kernels.

The implementation-grade design is:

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

`TryRuntimeIntrinsic` performs guard + kernel in **one** interpreter dispatch:

- on hit: consumes `operands`, executes the canonical kernel, pushes one result, falls through;
- on miss: leaves the stack unchanged and branches to `miss_offset`.

That mirrors the useful CFG shape of `TryInvokeExact`, while doing no method lookup or activation.

`RuntimeIntrinsic` is for sites whose semantic and representation proof needs no runtime miss path.

## Critical Int representation rule

Static type `Int` does **not** imply an immediate integer tag. LargeInt is also Int.

Therefore every intrinsic site separates:

```text
semantic domain:
    Int × Int

fast representation shape:
    ImmediateInt × ImmediateInt
```

The first Int fast path handles immediate inputs. LargeInt inputs miss `TryRuntimeIntrinsic` and enter the ordinary canonical path.

Overflow of two immediate inputs is different: the fast kernel may promote the **result** to LargeInt through the existing BigInt helper. Overflow is not a miss or deoptimization.

## Operation identity versus representation shape

Do not create one semantic ID for every pair such as `NumberAddIntInt`, `NumberAddFloatFloat`, etc.

Use:

```text
RuntimeIntrinsicOperation::NumberAdd
+
RuntimeIntrinsicFastShape::ImmediateIntImmediateInt
```

or:

```text
RuntimeIntrinsicOperation::NumberAdd
+
RuntimeIntrinsicFastShape::FloatFloat
```

The operation identifies canonical semantics. The shape identifies the optimized representation lane.

## Program documents

| File | Purpose |
|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | end-to-end architecture and authority model |
| [DATA-MODEL.md](DATA-MODEL.md) | exact source/in-memory/portable data structures |
| [BYTECODE-CONTRACT.md](BYTECODE-CONTRACT.md) | instruction, stack and CFG contract |
| [SEMANTIC-AUTHORITY.md](SEMANTIC-AUTHORITY.md) | proof requirements and eligibility gates |
| [LOWERING-CFG.md](LOWERING-CFG.md) | exact compiler insertion into current bilateral lowering |
| [KERNEL-FACTORIZATION.md](KERNEL-FACTORIZATION.md) | canonical helper extraction and primitive reuse |
| [ARTIFACT-CONTRACT.md](ARTIFACT-CONTRACT.md) | V33/V19 persistence/admission plan |
| [SOURCE-MAP.md](SOURCE-MAP.md) | concrete files/symbols to edit |
| [INTRINSIC-CATALOG.md](INTRINSIC-CATALOG.md) | prioritized operation catalog |
| [IMPLEMENTATION-SEQUENCE.md](IMPLEMENTATION-SEQUENCE.md) | patch ordering and gates |
| [MILESTONES.md](MILESTONES.md) | milestone exit criteria |
| [VERIFICATION.md](VERIFICATION.md) | correctness/performance verification |
| [RISKS.md](RISKS.md) | failure modes and stop conditions |
| [DECISIONS.md](DECISIONS.md) | durable rulings |
| [tickets/](tickets/README.md) | granular implementation tickets |

## Ticket register

| ID | Work | Priority |
|---|---|---:|
| [RIF-001](tickets/RIF-001-runtime-intrinsic-identity-and-proof.md) | shared operation vocabulary, native metadata, semantic eligibility projection | P0 |
| [RIF-002](tickets/RIF-002-bytecode-and-vm-execution.md) | executable site, TryRuntimeIntrinsic/RuntimeIntrinsic and VM execution | P0 |
| [RIF-003](tickets/RIF-003-numeric-int-float-fast-paths.md) | one Int operator, then Float/mixed numeric lanes | P0 |
| [RIF-004](tickets/RIF-004-immediate-value-fast-paths.md) | Bool/Char/Option immediate operations | P1 |
| [RIF-005](tickets/RIF-005-structural-stdlib-fast-paths.md) | String and collection structural kernels | P1 |
| [RIF-006](tickets/RIF-006-source-wrapper-intrinsics.md) | certified source-wrapper elimination | P1–P2 |
| [RIF-007](tickets/RIF-007-protocol-kernel-specialization.md) | iterator, Hash and equality witness specialization | P2 |
| [RIF-008](tickets/RIF-008-artifact-validation-and-parity.md) | V33/V19 persistence, admission, source-free parity | P0 cross-cutting |

## First campaign

```text
RTO-001: measure exact operator/candidate frequency
  -> RIF-001A: RuntimeIntrinsicOperation + native mapping
  -> RIF-001B: semantic lowering eligibility for one exact numeric candidate
  -> RIF-002A: executable site + TryRuntimeIntrinsic
  -> RIF-002B: artifact V33 / bytecode ABI V19
  -> RIF-003A: one Int immediate×immediate operation
  -> Ecom fiscal + microbenchmark reprofile
  -> RIF-003B: Float×Float arithmetic/comparison
  -> reprofile
  -> only then expand catalog
```

Do not implement the whole intrinsic catalog before the first slice proves both semantic safety and measurable structural removal.
