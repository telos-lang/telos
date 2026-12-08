# HOF-R005 Rust iterator probe

Date 2026-12-08. Source and rustc revision af3d95584dbddcae597890340995509a7fb47a50; rustc 1.99.0-nightly (2026-07-09), LLVM 22.1.8, aarch64-apple-darwin. Original [fixture](../../fixtures/collections/hof_rust_iterator_probe.rs). Raw outputs under ignored .artifacts/upstream-source/rust/probe/. Run in temporary directory with fixture copied as hof_probe.rs:

```bash
rustc -vV
rustc --edition=2024 --crate-type=lib -C opt-level=3 -C panic=abort --emit=llvm-ir,asm,mir hof_probe.rs
rustc --edition=2024 --crate-type=lib -C opt-level=0 --emit=mir -o unoptimized.mir hof_probe.rs
rustc --edition=2024 --test -C opt-level=3 hof_probe.rs -o hof_tests
./hof_tests
```

All commands succeeded; 2 tests passed. Test profile uses default panic strategy unlike IR build.

| Function | LLVM lines | alloca | Non-intrinsic call sites | Observed behavior |
|---|---:|---:|---:|---|
| pipeline | 79 | 0 | 0 | four-element unrolled arithmetic loop plus tail |
| manual | 86 | 0 | 0 | similar loop shape, distinct IR |
| dynamic | 39 | 1 | 2 indirect | single source loop, borrowed callbacks |
| early | 25 | 0 | 0 | one loop, early exit, two-word Option return |
| pair_fold | 64 | 0 | 0 | vector reduction intrinsic, scalar tail, count from length |
| capture_field | 5 | 0 | 0 | x + 3 |

Counts static function bodies only, no dynamic counts, LLVM intrinsics excluded from call count. Dynamic has two lifetime marker intrinsic sites; pair_fold one vector reduction intrinsic. No allocation calls in these bodies, but dynamic callbacks may allocate. Absence of alloca not absence of stack use: pipeline ARM64 saves/restores x19/x20. LLVM vector-body label does not itself prove SIMD arithmetic; pipeline assembly uses scalar mul/csel with four-way unrolling, pair_fold IR uses vector arithmetic.

Unoptimized MIR excerpt normalized:
```text
closure0 { threshold: &threshold }
closure1 { factor: &factor }
Filter<Copied<Iter<i64>>, closure0>
Map<Filter<...>, closure1>
fold(0, wrapping_add)
capture_field: closure { pair: copy pair.0 }
```
Normalized ARM64 main loop body for pipeline (representative operations, not full exact assembly):
```asm
ldp x15, x16, [x13, #-16]
mul x5, x15, x3
cmp x15, x2
csel x15, x5, xzr, gt
add x8, x15, x8
```
The full loop loads four elements, computes wrapping multiply for each and selects zero for rejected values, combines accumulators, loops. Legal because these arithmetic operations cannot throw and do not have side effects. No such speculation for arbitrary callbacks.

Test differential uses empty, singleton, mixed signed, overflow-extreme arrays, four thresholds and four factors (64 cases), compares static and dynamic vs manual, and early vs find_map reference. Effect test expects p(1), p(2), m(2), f(20) and no later evaluation. Tests passed. No benchmark or dynamic allocation counters, no separate-compilation test, no isolated pass attribution. Next: equivalent Telos fixtures after normative collection/closure audit; distinguish eager pipeline from Rust lazy pipeline.
