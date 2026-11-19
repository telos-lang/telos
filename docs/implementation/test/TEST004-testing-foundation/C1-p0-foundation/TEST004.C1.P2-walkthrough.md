# TEST004.C1.P2 Walkthrough (Lane B — Hypothesis P0.B + P0.C)

## Implemented
- `P0-C05`: Renamed `FailureOrigin` → `PropertyFailureOrigin`; expanded `Statistics` with `attemptedExamples`, `validExamples`, `discardedExamples`, `shrinkEvaluations`, `acceptedShrinks`, `verificationReplays` + compat accessors `generatedExamples`, `discards`.
- `P0-C06`: Added `Discard`, `FilterDiscard`, `Assume.that`, and typed `Evaluator` classification (`Returned`, `Discarded`, `Raised`, `AssertionRaised`).
- `P0-C07..C08`: Updated `Settings` (`maxExamples: 100`, `maxDiscards: 1000`, `maxAttempts: 1100`, `maxShrinkEvaluations: 5000`, `maxAcceptedShrinks: 500`, `maxShrinkSteps` alias) and `SearchEngine.runPhases` (explicit, persisted reserved, edge, fresh).
- `P0-C09`: Updated `Shrinker.shrink` to take `Statistics` snapshot and track `shrinkEvaluations`, `acceptedShrinks`, and `verificationReplays`.
- `P0-C10`: Added `HealthFailure` and `Deadline` (injectable `Clock`), migrating `PropertyResult::GaveUp`.
- `P0-C11..C17`: Added `RegionKind`/`Region`/`SizeBudget` hooks on `DrawData`, `IndexStrategy`, `BytesStrategy`, `TextStrategy`, `MapStrategy`, `OptionalStrategy`, `Product2Strategy`, `Product3Strategy`, `OneOfStrategy`, `ListStrategy`, `FilterStrategy`, `FlatMapStrategy`, `RecursiveStrategy`, and `EdgeProviderFactory`.

## Verified / Blocker
- `ARCHON_TOOLCHAIN=. target/debug/archon check --manifest-path packages/hypothesis/Archon.toml`: **0 errors**.
- Runtime execution of `packages/hypothesis` tests is `BASELINE_BLOCKED` by pre-existing `Strategy.draw` `.telosc` lowering (`missing runtime conformance recipe for semantic slot 0`) and `telos dev run` live-Universe errors.
