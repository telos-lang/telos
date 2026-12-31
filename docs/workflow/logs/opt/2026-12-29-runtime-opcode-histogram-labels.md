# Runtime opcode labels agree with bytecode indices

2026-12-29 UTC · [Runtime Priority 0](../../plans/optimization/runtime/next/priority-0/README.md) · STRUCTURAL_VERIFIED

The run used `candidate/foundational-consolidation-20261216` over `201284b75064508405a0c8715d63218a615f0d39`. The [starting state](../../plans/optimization/runtime/next/priority-0/before.txt), [edited file hashes](../../plans/optimization/runtime/next/priority-0/edits.csv) and [guest inventory](../../plans/optimization/runtime/next/priority-0/guest-inputs.csv) identify the working copy, build and Universe.

## Correction

The hand-maintained histogram named 28 numeric entries incorrectly. For example, index 78 meant `Enum` but printed `RaiseNonIterableStarOperand`. The mismatch also affected adjacent opcode pairs. Optimizations chosen from those names could target the wrong instruction.

[Bytecode](../../../../telos-core/src/bytecode.rs) now defines numeric indices and labels together. The exhaustive match keeps the numeric contract. Compile-time checks reject duplicate or invalid assignments. [Histogram reporting](../../../../telos-core/src/opcode_stats.rs) consumes the same names for singles and pairs.

| Metric | Before | After |
|---|---:|---:|
| Distinct numeric assignments | 185 | 185 |
| Incorrect labels | 28 | 0 |

## Evidence and limits

The [index comparison](../../plans/optimization/runtime/next/priority-0/labels.csv) checked all assignments against the pre-change source. The [focused commands](../../plans/optimization/runtime/next/priority-0/focused.sh) ran the `opcode-histogram` test for numeric identity, adjacent pairs and warmup reset. [One selected test passed](../../plans/optimization/runtime/next/priority-0/focused.txt). Separate [Ecom](../../plans/optimization/runtime/next/priority-0/mix.jsonl) and [package](../../plans/optimization/runtime/next/packages/diagnostic-mix.jsonl) release runs exercised both policies on Apple M1 Pro.

This repairs attribution. The histogram changes execution batching, so its observations do not measure release speed. Use the [independent timing driver](2026-12-29-runtime-ecom-policy-benchmarks.md) for that comparison.
