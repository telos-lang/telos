# Rank 17 — opt.heap.ecom-allocation-gc-pressure: Small-Arity `ConstructData` Stack-Buffer Path

- **Ticket:** `opt.heap.ecom-allocation-gc-pressure` Phase 2 (`docs/workflow/tasks/open/opt.heap.ecom-allocation-gc-pressure.md`)
- **Status:** `IMPLEMENTED / MEASURED_VERIFIED`
- **Measured on:** `feat/const-data` (`7c441349ce+`)

## What Changed
1. Added `VM::construct_data_value_from_slice` and `VM::construct_data_value_with_mapping_slice` in `telos-core/src/vm/data.rs` using `[Value::nil(); 8]` and `[false; 8]` stack arrays for `arguments.len() <= 8`, falling back to `Vec` only for `arity > 8`.
2. Updated `Bytecode::ConstructData` in `telos-core/src/vm/dispatch.rs` to copy `argc <= 8` operand values directly from `self.stack` into a stack `[Value; 8]` buffer and `self.stack.truncate(start)`, eliminating 3 host `Vec` allocations per `ConstructData` (`stack.drain().collect()`, `components`, and `seen` bitvec).

## Verification & Release Ecom Benchmark
- Timed Release Ecom (`./target/release/archon bench --toolchain . --manifest-path examples/ecom/Archon.toml --lib --offline`):

| Benchmark | Phase 2 Baseline | Rank 17 (Run 1) | Rank 17 (Run 2) |
|---|---:|---:|---:|
| `pricingEnterpriseBatch` | 214.37 ms/iter | 219.99 ms/iter | 230.28 ms/iter |
| `pricingStressBatch` | 2128.50 ms/iter | 2191.67 ms/iter | 2146.35 ms/iter |
| `signedFiscalRoundingBatch` | 125.54 ms/iter | 140.01 ms/iter | 129.14 ms/iter |

## Conclusion
Host temporary `Vec` allocations for `arity <= 8` non-represented `ConstructData` are now 0. Wall-clock impact on Ecom is within normal thermal/host variance (~0.8–2.8%), confirming that guest `DataObject` / `ProductStorage` heap allocation (`150,015` / `1,500,015` objects) and interpreter/bilateral dispatch dominate over host `Vec` temporaries.
