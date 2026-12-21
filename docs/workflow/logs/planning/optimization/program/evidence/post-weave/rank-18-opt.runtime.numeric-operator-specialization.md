# Rank 18 — opt.runtime.numeric-operator-specialization: `TryRuntimeIntrinsic` Immediate `Int` Bilateral Fast Path

- **Tickets:** `opt.runtime.numeric-operator-specialization` (`docs/workflow/tasks/open/opt.runtime.numeric-operator-specialization.md`), `opt.proof.runtime-intrinsic-identity-and-proof` / `opt.bytecode.bytecode-and-vm-execution` / `opt.runtime.numeric-int-float-fast-paths` (`docs/workflow/plans/runtime-intrinsics-fast-path/`)
- **Status:** `IMPLEMENTED / MEASURED_VERIFIED`
- **Measured on:** `feat/const-data` (`7c441349ce+`)

## What Changed
1. **Shared runtime-intrinsic vocabulary (`telos-common/src/runtime_intrinsic.rs`):** Added `RuntimeIntrinsicOperation`, `RuntimeIntrinsicFastShape::ImmediateIntImmediateInt`, and `RuntimeIntrinsicExecutor` (`IntMulI64`, `IntAddI64`, `IntSubI64`, `IntLessI64`, `IntLessEqualI64`, `IntGreaterI64`, `IntGreaterEqualI64`).
2. **Shared immediate-`Int` kernels (`telos-core/src/primitive/number.rs`):** Factored `int_add_i64_kernel`, `int_sub_i64_kernel`, and `int_mul_i64_kernel` (checked `i64` fast path + `i128` overflow promotion to `BigInt` / `LargeInt` with bit-limit check) and routed both `number_add`/`number_sub`/`number_mul` `PromotedPair::Int` arms and RIF through them.
3. **Bytecode & artifact contract (`telos-core/src/bytecode.rs`, `telos-compiler-artifact/src/executable/instruction.rs`, `telos-core/src/artifact/{instruction,validate}.rs`, `telos-core/src/compiler/lib/jumps.rs`, `telos-core/src/modules/canonical_artifact.rs`):** Added `Bytecode::TryRuntimeIntrinsic { executor, operands, miss_offset }` (tag `156`, portable tag `157`, `ConditionalBranch` with `StackTransfer::Conditional`).
4. **VM execution (`telos-core/src/vm/dispatch.rs`):** On `(lhs.as_int(), rhs.as_int())`, consumes both operands, runs the shared kernel/comparison, and pushes the result; on miss (e.g., `LargeInt`, `Float`, or custom `Number` subclass), leaves both operands on the stack and branches to `miss_offset`.
5. **Bilateral compiler lowering (`telos-core/src/compiler/lib/expr.rs`):** In `compile_bilateral_binary`, emits `TryRuntimeIntrinsic` when `plan.direct` is `OrientationPlan::Admitted` with `EntryEvidence::Proven`, `ConstNativeRegistry::canonical().operation(callable)` matches `{*, +, -, <, <=, >, >=}`, `plan.direct_boundary` is not `Checked(_)`, and no `call_environment_recipes` entry exists; misses fall directly into the existing bilateral fallback without re-evaluating operands.

## Verification & Results
- Artifact & unit tests:
  - `RUSTFLAGS='' cargo test -p telos-compiler-artifact --lib` -> 68 passed, 0 failed.
  - `RUSTFLAGS='' cargo test -p telos-core --lib primitive::number` -> 2 passed, 0 failed.
  - `RUSTFLAGS='' cargo test -p telos-core --lib bilateral_int_operators_emit_try_runtime_intrinsic` -> passed.
- Timed Release Ecom (`./target/release/archon bench --toolchain . --manifest-path examples/ecom/Archon.toml --lib --offline`, uninstrumented):

| Benchmark | Phase 0 Baseline | Phase 2 Baseline | Phase 3 (`opt.runtime.numeric-operator-specialization`) | Phase 2 -> 3 Delta | Total Speedup |
|---|---:|---:|---:|---:|---:|
| `pricingEnterpriseBatch` | 262.10 ms/iter | 214.37 ms/iter | **181.73 ms/iter** | -32.64 ms (-15.23%) | **1.44x** |
| `pricingStressBatch` | 2643.83 ms/iter | 2128.50 ms/iter | **1749.46 ms/iter** | -379.04 ms (-17.81%) | **1.51x** |
| `signedFiscalRoundingBatch` | 165.45 ms/iter | 125.54 ms/iter | **98.15 ms/iter** | -27.39 ms (-21.82%) | **1.69x** |

- Instrumented Structural Counters (`--features opcode-histogram,runtime-counters,perf-observability`):
  - `signedFiscalRoundingBatch`: `TryRuntimeIntrinsic` = **250,625**, `route(sel=...)` **351,910 -> 101,285** (**-71.2%**; remaining 101,285 are `~/` and `%`), retired instructions **10,267,240 -> 9,765,990**.
  - `pricingEnterpriseBatch`: `TryRuntimeIntrinsic` = **300,000**, `route(sel=...)` **400,000 -> 100,000** (**-75.0%**; remaining 100,000 are `%`), retired instructions **9,800,195 -> 9,200,195**.
