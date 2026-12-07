# Rank 19 — RIF Phase G (`~/` and `%`) + `ProductStorage` Inline Words (`opt.data.compact-immutable-values` / `opt.heap.ecom-allocation-gc-pressure`)

- **Tickets:** `opt.runtime.numeric-operator-specialization` / `opt.runtime.numeric-int-float-fast-paths` Phase G (`~/` and `%` for `ImmediateInt`), `opt.data.compact-immutable-values` / `opt.heap.ecom-allocation-gc-pressure` (`ProductStorage` inline `[u64; 2]`)
- **Status:** `IMPLEMENTED / MEASURED_VERIFIED`
- **Measured on:** `feat/const-data` (`d925e0c99+`)

## What Changed
1. **RIF Phase G (`~/` and `%` for `ImmediateInt`):**
   - Added `NumberFloorDivide` / `NumberRemainder` and `IntFloorDivI64` / `IntModI64` to `telos-common/src/runtime_intrinsic.rs`, `telos-compiler-artifact/src/executable/instruction.rs`, and `telos-core/src/artifact/instruction.rs`.
   - Wired `BinaryOp::IntegerDivide` and `BinaryOp::Modulo` in `telos-core/src/compiler/lib/expr.rs` (`eligible_bilateral_int_intrinsic`).
   - Executed `num_integer::Integer::div_floor` / `mod_floor` in `telos-core/src/vm/dispatch.rs` when `b != 0 && !(a == i64::MIN && b == -1)`, falling through to `miss_offset` (generic bilateral path) on divide-by-zero, `i64::MIN / -1`, `LargeInt`, or `Float`.
2. **`ProductStorage` Inline `[u64; 2]` Buffer (`telos-core/src/product/storage.rs` + `telos-core/src/vm/data.rs`):**
   - Replaced `ProductStorage::words: Box<[u64]>` with `ProductWords::Inline { len: u8, words: [u64; 2] }` for `word_len <= 2` (covering 1-word `Money`, 2-word `Rate`, and 2-word boxed `Value` products) and `ProductWords::Heap(Box<[u64]>)` fallback for `word_len > 2`, eliminating 1 heap allocation per `ProductStorage` construction and 1 pointer indirection per `GetDataComponent` load.
   - Marked `ProductStorage::new`, `load_component`, and `VM::read_data_component_or_represented` `#[inline]`.

## Verification & Results
- Artifact & unit tests:
  - `RUSTFLAGS='' cargo test -p telos-compiler-artifact --lib` -> 68 passed, 0 failed.
  - `RUSTFLAGS='' cargo test -p telos-core --lib bilateral_int_operators_emit_try_runtime_intrinsic` -> passed (including `(-5 ~/ 2) * 10 + (-5 % 2) == -29`).
- Timed Release Ecom (`./target/release/archon bench --toolchain . --manifest-path examples/ecom/Archon.toml --lib --offline`, uninstrumented steady-state):

| Benchmark | Phase 0 Baseline | Phase 3 (`opt.runtime.numeric-operator-specialization`) | Phase 4 (Rank 19) | Phase 3 -> 4 Delta | Total Speedup |
|---|---:|---:|---:|---:|---:|
| `pricingEnterpriseBatch` | 262.10 ms/iter | 181.73 ms/iter | **166.28 ms/iter** | -15.45 ms (-8.50%) | **1.58x** |
| `pricingStressBatch` | 2643.83 ms/iter | 1749.46 ms/iter | **1677.84 ms/iter** | -71.62 ms (-4.09%) | **1.58x** |
| `signedFiscalRoundingBatch` | 165.45 ms/iter | 98.15 ms/iter | **90.15 ms/iter** | -8.00 ms (-8.15%) | **1.84x** |

- Instrumented Structural Counters (`--features opcode-histogram,runtime-counters,perf-observability`):
  - `signedFiscalRoundingBatch`: `TryRuntimeIntrinsic` = **351,910** (100% hit), `BilateralPreferReflected` = **0**, `TryInvokeExact` = **0**, `route(sel=...)` = **0** (down from 351,910 in Phase 2), retired instructions **9,563,420** (down from 10,267,240).
  - `pricingEnterpriseBatch`: `TryRuntimeIntrinsic` = **400,000** (100% hit), `BilateralPreferReflected` = **0**, `TryInvokeExact` = **0**, `route(sel=...)` = **0** (down from 400,000 in Phase 2), retired instructions **9,000,195** (down from 9,800,195).
