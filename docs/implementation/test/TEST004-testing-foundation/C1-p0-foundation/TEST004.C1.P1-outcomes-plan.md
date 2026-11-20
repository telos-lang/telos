---
id: TEST004.C1.P1
category: TEST
program: TEST004
checkpoint: TEST004.C1
plan: P1
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
---

# TEST004.C1.P1 — Common Outcomes and Failure Identities (Lane A / P0.A)

**Owned paths:** `packages/testkit/**`, `packages/hypothesis/src/integration/**`, `packages/hypothesis/src/core/failure.telos` (rename in `P0-C04`).

## Frozen Contracts

See [CHECKPOINT.md](CHECKPOINT.md#frozen-p0-contracts-no-lane-may-deviate) for `TestLane`, `TestId`, `SourceIdentity`, `TestPhase`, `CrashKind`, `ErrorType`, `FailureOrigin` (and its equality contract), `TestOutcome`, and the Hypothesis → `TestOutcome` mapping.

## Tasks & Commits

- **T1 (`P0-C01`) — FIXED identity/phase/origin:** Add `identity.telos`, `phase.telos`, `origin.telos` under `packages/testkit/src/`. Implement `FailureOrigin.sameOrigin` with explicit `match` on both sides. Add `[tests]` to `packages/testkit/Archon.toml` (`namespace = "testkit_tests"`, `path = "tests/runtime/src"`). Gate tests: `A-G2`, `A-G3`, `A-G4`.
- **T2 (`P0-C02`) — FIXED value/failure/outcome:** Add `value.telos`, `failure.telos`, `outcome.telos` under `packages/testkit/src/`. Gate test: `A-G1`.
- **T3 (`P0-C03`) — FIXED harness rewiring:** Add `legacy.telos` (`renderLegacy(outcome) -> String`) and `AssertionRaised` error subclass. Rewire `Harness.runCase` to construct `TestOutcome` first and render via `renderLegacy`. Type-discriminate `AssertionRaised` vs other errors (`ErrorType(error.class.name)`, `site: None`). Gate tests: `A-G6`, `A-G7`.
- **T4 (`P0-C04`) — FIXED Hypothesis adapter:** After Lane B's rename (`PropertyFailureOrigin`) and `Statistics`/`HealthFailure` updates, add `testkit = { path = "../testkit" }` to `packages/hypothesis/Archon.toml` and `packages/hypothesis/src/integration/outcome.telos` implementing the frozen mapping. Gate test: `A-G5`.

## Verification

```sh
RUSTFLAGS='' cargo build -p archon -p telos-cli
ARCHON_TOOLCHAIN=. target/debug/archon test --manifest-path packages/testkit/Archon.toml
```
