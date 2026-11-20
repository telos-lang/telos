# TEST004.C1.P1 Walkthrough (Lane A — Common Outcomes)

## Implemented
- `packages/testkit/src/identity.telos`: `TestLane`, `TestId`, `SourceIdentity` with structural equality.
- `packages/testkit/src/phase.telos`: `TestPhase`, `CrashKind`, `ErrorType`.
- `packages/testkit/src/origin.telos`: `FailureOrigin` with explicit `match` in `sameOrigin`.
- `packages/testkit/src/value.telos`, `failure.telos`, `outcome.telos`: `TestValue`, `AssertionRelation`, `AssertionFailure`, `PropertyFailureDetail`, `FailureDetail`, `TestFailure`, `TestOutcome` (6 closed variants).
- `packages/testkit/src/assertion.telos`, `legacy.telos`, `harness.telos`: `AssertionRaised`, `LegacyRenderer.render`, `Harness.evaluateCase` + `runCase` building `TestOutcome` before rendering.
- `packages/hypothesis/src/integration/outcome.telos`: `OutcomeAdapter.toTestOutcome` (`P0-C04`).

## Verified
- `ARCHON_TOOLCHAIN=. target/debug/archon test --manifest-path packages/testkit/Archon.toml`: **14 passed, 0 failed**.
- `ARCHON_TOOLCHAIN=. target/debug/archon check --manifest-path packages/hypothesis/Archon.toml`: **0 errors** (covers `OutcomeAdapter`).
