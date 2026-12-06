# M6 — NumberMul forcing-slice acceptance evidence

Status: **correctness and same-binary performance demonstrated; final acceptance open**.

## Measured release control

On Apple Silicon macOS, `RUSTFLAGS='' cargo run --release -p telos-core --example rif_m6_bench` completed with the repository release profile (opt-level 3, fat LTO, one codegen unit, no runtime counters/tracing). The measured implementation contains the changes through `6e4079116` and the subsequent test-only cold/source-free regressions; the working tree also contained existing `expr.rs` formatting changes. The harness compiles once, clones the lowering products, clears only entry-module RIF projections in the control, confirms emitted site counts, and alternates 9 timed samples after 2 warmups per lane. Compilation and VM materialization are excluded. Units are ns per guest loop iteration, not ns per multiplication.

| Workload | RIF median [min,max] | Generic median [min,max] | Generic / RIF |
|---|---:|---:|---:|
| immediate | 826.55 [816.35,977.02] | 1427.15 [1405.91,1569.34] | 1.727x |
| mixed | 2280.15 [2212.02,2604.90] | 2552.06 [2474.11,2674.87] | 1.119x |
| generic addition | 1428.43 [1403.36,1742.17] | 1444.11 [1403.91,1506.87] | 1.011x |

The immediate loop has 42.1% lower elapsed time; mixed is 10.7% lower. Generic addition is a neutral same-binary control. Mixed and generic sample ranges overlap. Concurrent local compilation/test processes existed during this run; repeat under quiescent conditions before publishing a final performance claim. No cross-binary layout effect is isolated by this same-binary experiment. The binary was stripped; release assembly has not been inspected. Do not treat previous rank-19 timings as a controlled baseline for this implementation.

## Verification

- `compiler_runtime_intrinsic_m6`: 6/6, including same-binary differential (small/negative/overflow/LargeInt both positions), cold/hot evaluation once, mixed loop, nested scopes, golden custom arithmetic and ordering fixtures.
- `package_runtime_intrinsic_formal_admission_rejects_hostile_mutations`: pass, including missing/empty/wrong/sibling-only Universe anchor (`03909a8ff`).
- `m6_number_mul_intrinsic_survives_source_free_package_loading`: pass, exactly one portable NumberMul proof and one guarded opcode; source removed, outputs and counters agree (4 attempts, 2 hits, 2 misses/fallbacks, 1 overflow promotion).
- `deferred_miss_clears_stale_world_and_relocates_open_capture`: pass; synthetic VM bytecode verifies current-world lookup after stale lease and actual open capture relocation/write/release/close.
- `vm::runtime_intrinsic` with `runtime-counters`: 6/6 at `ce04f6570`, includes zero actual heap allocations and test-only structural probes on direct hit and representation-miss guard. Positive cold dispatch activates probes. Probe counts are scoped to instrumented entry points; they are not global allocation or whole-program accounting.
- Earlier arithmetic corpus run passed all preceding cases and failed the final relations fixture. Its syntax/API migration is being verified separately; do not mark the whole corpus passed until resolved.

## Open M6 gates

1. Confirm final arithmetic fixture output unchanged, rerun entire arithmetic corpus.
2. Extend exact hot-region bytecode assertions to distinguish preservation/reload from normal operand acquisition; assert all relevant opcode counters on a hot workload. Audit remaining dispatch-world exhaustion and unwind checks.
3. Run counter-free current Archon Ecom pricing/fiscal controls, compare with a provenance-known baseline; isolate cross-binary interpreter layout using no-op/control workloads and inspect release guard assembly. Keep benchmark profiles consistent. The existing old Archon binary was preserved locally but has unverified source provenance.
4. Only after gates are satisfied advance to M7; no catalog expansion before then.
