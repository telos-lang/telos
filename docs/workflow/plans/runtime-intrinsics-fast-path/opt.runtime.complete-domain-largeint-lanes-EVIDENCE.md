# opt.runtime.complete-domain-largeint-lanes — Guarded complete integer domain

## Domain and admission

The new coverage is a property of the admitted **guarded Int × Int operand domain**, not a statement that all values accepted by a Number-owned callable are Int. The exact callable and native binding still authorize the operation; the original TryRuntimeIntrinsic miss edge remains in the artifact. Both the immediate lane and the borrowed lane must reject non-Int values, including Option wrappers and existential carriers, without modifying operands. A selected Number comparison with a statically closed Int receiver can still receive a Float through its Number parameter; that call retains the original selected-send fallback. CanonicalDomain guarantees on Number-owned and Int operations are not authorized.

Comparisons use BorrowedInt::Small(i64) or BorrowedInt::Large(&BigInt). The mixed comparison converts the borrowed heap magnitude to i64 only when it fits, otherwise its sign determines ordering relative to any i64; the large/large comparison uses the exact borrowed order. There is no owned temporary BigInt for comparison. The result is a canonical Bool or Ordering singleton. The ordinary native comparison uses the same borrowed kernel.

Arithmetic uses the same borrowed operand model and the canonical integer resource policy. The result buffer for large/large arithmetic is produced by the shared type-meta kernel; mixed arithmetic uses num-bigint's scalar operators and the same bit-limit check. Scalar operator internals may copy a borrowed magnitude into the owned result buffer; this is not evidence of zero host allocations. Heap operand borrows end before error construction and result normalization. A fitting result collapses to immediate Int, otherwise one LargeInt result is published. A semantic-lane error does not decline or enter fallback. Division and modulo are deliberately outside this complete-domain slice.

## Attribution

The runtime-local executor is still resolved from the trusted operation/shape/coverage lane contract. No portable executor identity or mutable policy is serialized. An immediate hit increments fast_hits, a borrowed lane hit increments slow_lane_hits, a value outside the guarded domain increments representation_misses and generic_fallbacks. Allocation counts describe published heap results; overflow_promotions counts only promotion from an immediate pair, not a normal LargeInt result. Resource-error allocations are not included in the result-allocation counter.

M6's historical deferred generic-dispatch controls deliberately pin NumberMul to FastShapeOnly in cloned compiler lowering products. The same-binary M6 timing harness retains only NumberMul and also pins coverage, so its mixed workload still tests the original miss behavior. New default source-free arithmetic tests check CompleteSemanticDomain.

## Verified comparison evidence

Commit `474cad3ff`:
- `complete_int_comparison_preserves_all_carriers_and_allocates_nothing`: 980 comparisons across all four pairs, positive/negative 4096-bit magnitudes, zero, i64 edges, deliberately unnormalized heap integers. Direct VM result publication and actual Telos heap allocation deltas verified; no generic structural probes on hits. Float and immediate/heap-backed Some miss without changing stack operands.
- `m7_selected_relational_predicates_use_scratch_free_cold_send`: optimized/generic parity, direct hit and cold-send structure.
- `complete_int_comparison_survives_source_free_package_loading`: guarded complete-coverage rows, source removed, exact outputs and fast/slow/miss attribution match source execution; the Float argument remains a generic miss.
- `m7_predicates_and_ordering_survive_source_free_package_loading`: all five comparison operations survive source-free admission with new slow-lane attribution.

## Verified arithmetic evidence

- `complete_int_arithmetic_matches_canonical_kernel_and_normalizes_result`: 729 combinations of three operations, nine values per operand and three numeric limits; exact canonical BigInt oracle, normalization, preservation of operands, errors without fallback, result allocation and overflow attribution passed.
- `m7_add_sub_guarded_arithmetic_differential`: optimized and generic output parity, two immediate hits and two semantic slow-lane hits per operation; no generic fallback.
- `runtime_intrinsic_formal_admission_rejects_all_hostile_mutations_and_round_trips`: complete integer coverage accepted, complete Float coverage rejected, prior hostile cases retained.
- `telos-common` runtime intrinsic contract tests: 4/4. Counter-enabled core and M6 example cargo check passed.
- Direct invocation of test executables without Cargo's configured `RUST_MIN_STACK=33554432` caused test-thread stack overflow; the corrected Cargo run of the hostile matrix passed.

- Pinned M6 hot-hit/cold-miss structural regression: passed (88.86 s).
- Complete-domain NumberMul source-free package regression: passed (96.30 s).
- Complete-domain NumberAdd/NumberSub source-free package regression: passed (94.99 s).

- `TELOS_GC_STRESS=1` complete-domain comparison source-free package regression: passed (66.63 s).

## Remaining acceptance

Fresh release measurements of immediate throughput versus the pre-expansion implementation remain required. The ordinary source and artifact runtime must still pass the full corpus and workspace regressions. Complete-domain equality/hash and any additional legal Int carrier need separate exact semantic authority and lane contracts; neither is inferred from representation. Physical producer/branch batching is now enabled only through the shared opt.runtime.safepoint-polling-fast-path service-boundary predicate and has separate opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion structural/source-free evidence; their release performance gate remains open. The M6 cross-binary acceptance gate is still open.
