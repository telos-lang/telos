---
id: TEST004.C1.P2
category: TEST
program: TEST004
checkpoint: TEST004.C1
plan: P2
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
---

# TEST004.C1.P2 — Hypothesis Search Accounting, Health, and Combinators (Lane B / P0.B + P0.C)

**Owned paths:** `packages/hypothesis/src/{core,property,engine,strategies,choices/span.telos}`, `packages/hypothesis/tests/**`.

## Frozen Contracts

See [CHECKPOINT.md](CHECKPOINT.md#frozen-p0-contracts-no-lane-may-deviate). `Strategy<T>` signature (`draw<P>(drawData) -> T where P |= ChoiceProvider`) and `ChoiceProvider` are **FIXED**.

## Tasks & Commits

### P0.B — Accounting, `assume`, Shrink/Verify, Health
- **T1 (`P0-C05`):** Rename `FailureOrigin` → `PropertyFailureOrigin` (no alias). Update `Statistics` with `attemptedExamples`, `validExamples`, `discardedExamples`, `shrinkEvaluations`, `acceptedShrinks`, `verificationReplays`, plus compatibility accessors `generatedExamples`, `discards`.
- **T2 (`P0-C06`):** Add `class Discard` (`Error` subclass) and `assume(_ condition: Bool) -> Unit`. Update `Evaluator` to classify `Returned(Bool)` / `Discarded(reason)` / `Raised(errorType, reason)` / `AssertionRaised(site)` by type (`error is Discard`).
- **T3 (`P0-C07`, `P0-C08`):** Update `Settings` (`maxExamples: 100`, `maxDiscards: 1000`, `maxAttempts: maxExamples + maxDiscards`, `maxShrinkEvaluations: 5000`, `maxAcceptedShrinks: 500`, `maxShrinkSteps` alias). Implement 4-phase search loop (`explicit`, `persisted` reserved, `edge`, `fresh` where `valid < maxExamples` and `attempted < maxAttempts` and `discarded <= maxDiscards`).
- **T4 (`P0-C09`):** Update `Shrinker.shrink` to take `Statistics` snapshot, count `shrinkEvaluations`, `acceptedShrinks`, and `verificationReplays` without altering `attempted`/`valid`/`discarded`.
- **T5 (`P0-C10`):** Add `HealthFailure` (`TooManyDiscards`, `AttemptsExhausted`, `GenerationErrors`, `SizeGrowth`, `NoBaseBranch`, `PersistedIncompatible`, `DeadlineExhausted`, `SparseFilter`) and migrate `PropertyResult.GaveUp(_ reason: String, _ health: HealthFailure, _ stats)`. Add `Deadline` abstraction with injectable `Clock`.
- Gate tests: `B-G1`..`B-G12` + extra health/error tests.

### P0.C — Strategy Combinators & Regions
- **T6 (`P0-C11`):** `IndexStrategy`, `BytesStrategy`, `TextStrategy`.
- **T7 (`P0-C12`):** `MapStrategy`, `OneOfStrategy`, `OptionalStrategy`, `Product2`/`Product3` + additive `DrawData.enterRegion`/`exitRegion` hooks.
- **T8 (`P0-C13`):** `ListStrategy` with element regions (supports nested `List<List<Int>>`).
- **T9 (`P0-C14`):** `FilterStrategy` (signals `Discard` on false, no retry loop; `SparseFilter` health).
- **T10 (`P0-C15`):** `FlatMapStrategy` (replay incompatibility by construction; no clamping/modulo).
- **T11 (`P0-C16`):** `RecursiveStrategy` with shared `SizeBudget`.
- **T12 (`P0-C17`):** End-to-end region fixtures and `EdgeProviderFactory`.
- Gate tests: `C-G1`..`C-G15`.

## Verification

```sh
python3 packages/hypothesis/scripts/run_runtime_tests.py --telos target/debug/telos
```
