# B9 release benchmark — timing and matched runtime counters

Candidate HEAD base: `cea11f6a1` (`candidate/foundational-consolidation-20261216`).
Benchmark Universe artifact: `/tmp/tuples-b.fFd0Br/b6-universe.telosc`
SHA-256: `11fa2f2182b01951eb2b93c5711370eaa0559585ae2499fe84aa37cce6c09bcb`.
Pinned backup `/tmp/tuples-b.fFd0Br/final.telosc` untouched (`18c9a77a61961048be6155ad12220e0b2a850637234430e3ae8cf045d7c17a9d`).

## Harness fixes required

1. `telos-core/examples/stable_tuple_bench.rs`: changed `value.count` to `value[#count]` in `mixed(_)` so labeled Tuple lookup uses `Tuple::[_ label: Symbol]` instead of colliding with the sequence `count` method (which panicked on `Iterate` conformance under `cea11f6a1`).
2. `telos-core/src/heap/mod.rs`: added `#[cfg(feature = "runtime-counters")] pub fn allocation_totals(&self) -> (u64, u64)` returning `(self.counters.total_allocations, self.counters.total_estimated_bytes)` so the example binary compiles under `--features runtime-counters`.

## Timing run (`timing.log`, release, default features, `n = 20000`)

Build completed in 6m 03s (fat LTO, `codegen-units = 1`).
Startup: `load_ns=794827291`, `semantic_compile_ns=90673875`, `Disabled vm_compile_and_init_ns=132873917`, `Enabled vm_compile_and_init_ns=123437750`.

Warm-round medians (rounds 3–9):

| Workload | Disabled | Enabled | Ratio | Delta |
| :--- | ---: | ---: | ---: | ---: |
| `ordinary(_)` | 14.666 ms | 14.725 ms | 1.004× | +0.40% |
| `positional(_)` | 7.313 ms | 7.110 ms | 0.972× | -2.77% |
| `mixed(_)` | 25.247 ms | 24.981 ms | 0.989× | -1.05% |
| `rest(_)` | 16.744 ms | 16.743 ms | 1.000× | -0.01% |

## Matched counter run (`counters.log`, release, `--features runtime-counters`, `n = 1000`)

Build completed in 9m 04s. Wall-clock timings are not published from the instrumented build.

| Workload | Disabled (allocs / est. bytes) | Enabled (allocs / est. bytes) |
| :--- | ---: | ---: |
| `ordinary(_)` | 1 / 40 | 1 / 40 |
| `positional(_)` | 1000 / 40000 | 1000 / 40000 |
| `mixed(_)` | 1000 / 40000 | 1000 / 40000 |
| `rest(_)` | 1 / 40 | 1 / 40 |

Both rounds (0 and 1) matched identically.
