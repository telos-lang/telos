# Runtime intrinsic fast-path plan

Status: **PLANNED — architecture recorded; implementation not started**  
Branch: `feat/const-data`  
Initial source audit baseline: `719494322a86b472f62f823143ad1e18d48c2b3f`  
Primary parent plans: [runtime-opt](../runtime-opt/README.md), [optimization](../optimization/README.md)

## Mission

Turn compiler-proven canonical operations into compact VM operations instead of replaying Telos method dispatch, method/native activation, bilateral probing, or trivial source-wrapper frames at every execution.

The target is not "make builtins magical by selector spelling". The target is:

```text
semantic analysis proves one exact canonical operation
  -> lowering publishes executable intrinsic evidence
  -> bytecode executes a canonical kernel directly
  -> guard failure, when required by Telos publication semantics,
     returns to the unchanged generic semantic path
```

This workspace owns the reusable **runtime-intrinsic fast-path architecture**. It does not replace language semantics owned by LANG003, callable/trait selection, native surface metadata, or the generic VM dispatcher.

## Why a separate plan

RTO-003 intentionally started with one guarded Int operator because Ecom fiscal arithmetic is a forcing workload. The same execution problem exists for Float arithmetic, scalar predicates, bit operations, Option tag tests, String/collection structural operations, and eventually exact iterator/hash/equality kernels.

A single architecture is preferable to accumulating unrelated `IntAdd`, `FloatAbs`, `ListSize`, and similar ad hoc bytecodes.

This plan therefore generalizes the optimization while keeping RTO-003 as the first measured numeric implementation slice.

## Existing substrate

Current Telos already provides the required architectural precedents:

- `Bytecode::Same` is a true compiler/VM intrinsic for `===`.
- Data and ADT semantics already lower to direct operations such as `LoadDataSingleton`, `ConstructData`, `GetDataComponent`, `LoadVariantSingleton`, and `GetVariantPayload`.
- `InvokeTraitSelected` and `InvokeResolvedAssociated` prove that exact semantic target identity can survive into executable metadata.
- `ExecutableSemanticPool` is the established bridge from stable semantic identities to VM-local executable state.
- `NativeIntrinsicId { BoolAnd, BoolOr, BoolNot }` already identifies a small set of compiler-recognized native semantics.
- numeric primitive kernels in `telos-core/src/primitive/number.rs`, `int.rs`, `float.rs`, and `math.rs` already contain the canonical host implementation that fast paths must reuse.
- the generic bilateral machinery remains a complete fallback for operators.

The new runtime-intrinsic identity must remain distinct from the existing `NativeIntrinsicId`: the latter currently describes special semantic/compiler-recognized native surfaces, while this plan describes a broader executable fast path.

## Core execution model

There are three materially different cases.

### A. Compile-time value

If static evaluation computes the result, emit no runtime intrinsic at all. Load/materialize the constant through the existing static-constant path.

### B. Permanently authoritative intrinsic

If the language/runtime authority proves that no observable publication can replace the operation at the site, emit the runtime intrinsic directly.

```text
GetLocal lhs
GetLocal rhs
RuntimeIntrinsicBinary NumericAddFloatFloat
```

### C. Canonical callable selected under invalidatable runtime authority

If the target is proven now but Telos semantics allow publication/redefinition that may invalidate it, emit a guard followed by the intrinsic and retain the generic fallback.

```text
GetLocal lhs
GetLocal rhs
GuardRuntimeIntrinsic site, miss -> slow
RuntimeIntrinsicBinary NumericMulIntInt
Jump done
slow:
    <existing LANG003 bilateral sequence>
done:
```

The guard peeks operands/authority and does not mutate the stack. The intrinsic consumes the operands only on the proven hit. The slow path remains the semantic floor.

## Non-goals

This plan does **not**:

- define new numeric semantics;
- infer intrinsics from selector strings;
- assume all Universe methods are immutable;
- replace LANG003 bilateral resolution;
- make arbitrary user methods intrinsic because their body "looks simple";
- serialize VM handles, world generations, function pointers, or quickening state;
- introduce a JIT;
- turn every native primitive into an intrinsic automatically.

## Program structure

| File | Purpose |
|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | executable model, authority, guards, kernel rules |
| [BYTECODE-CONTRACT.md](BYTECODE-CONTRACT.md) | proposed bytecode and stack/fallback semantics |
| [SEMANTIC-AUTHORITY.md](SEMANTIC-AUTHORITY.md) | exact proof required before intrinsic lowering |
| [INTRINSIC-CATALOG.md](INTRINSIC-CATALOG.md) | candidate operations and priority |
| [IMPLEMENTATION-SEQUENCE.md](IMPLEMENTATION-SEQUENCE.md) | ordered patches and source map |
| [VERIFICATION.md](VERIFICATION.md) | correctness, artifact, structural and timing gates |
| [DECISIONS.md](DECISIONS.md) | durable architecture decisions |
| [tickets/](tickets/README.md) | granular implementation work |

## Ticket register

| ID | Work | Priority |
|---|---|---:|
| [RIF-001](tickets/RIF-001-runtime-intrinsic-identity-and-proof.md) | runtime-intrinsic identity, descriptor registry, semantic proof projection | P0 |
| [RIF-002](tickets/RIF-002-bytecode-and-vm-execution.md) | guard + unary/binary/ternary bytecodes and VM execution seam | P0 |
| [RIF-003](tickets/RIF-003-numeric-int-float-fast-paths.md) | Int/Float arithmetic, comparison and scalar kernels | P0 |
| [RIF-004](tickets/RIF-004-immediate-value-fast-paths.md) | Bool/Char/Option immediate operations | P1 |
| [RIF-005](tickets/RIF-005-structural-stdlib-fast-paths.md) | String and collection structural kernels | P1 |
| [RIF-006](tickets/RIF-006-source-wrapper-intrinsics.md) | validated canonical source-wrapper elimination | P1–P2 |
| [RIF-007](tickets/RIF-007-protocol-kernel-specialization.md) | iterator, Hash and equality witness specialization | P2 |
| [RIF-008](tickets/RIF-008-artifact-validation-and-parity.md) | portable identity, admission validation and source-free parity | P0 cross-cutting |

## Recommended first campaign

```text
RTO-001 counters
  -> RIF-001 identity/proof
  -> RIF-002 guard + binary execution
  -> RIF-003 one Int operator selected by evidence
  -> RIF-003 Float add/mul/comparison slice
  -> reprofile Ecom + numeric microbenchmarks
  -> expand only where dispatch/activation remains material
```

Do not implement the entire catalog before proving the mechanism on one numeric site.
