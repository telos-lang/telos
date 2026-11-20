---
id: TEST004.C1.P4
category: TEST
program: TEST004
checkpoint: TEST004.C1
plan: P4
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
---

# TEST004.C1.P4 — Cross-Package Certification (`P0-C24`)

## Tasks

- **T1 (`P0-C24`):** Implement and run cross-package certification fixtures `P0-X1`..`P0-X5`:
  - `P0-X1`: `assume(false)`-heavy property → `Discarded` → `GaveUp(TooManyDiscards)` → `TestOutcome.Failed(PropertyGaveUp)`.
  - `P0-X2`: Two assertion sites A and B (`AssertionRaised` with distinct `SourceIdentity`) → `FailureOrigin.Assertion(A)` ≠ `FailureOrigin.Assertion(B)`.
  - `P0-X3`: Sparse `filter` → `GaveUp(SparseFilter)` with call-count guard proving no hidden retry loop.
  - `P0-X4`: `flatMap` replay with changed outer decision → explicit incompatibility.
  - `P0-X5`: `archon` source lane runs compile-pass, compile-fail, and intentionally mismatched fixture → three typed `SourceOutcome`s.
- **T2:** Regression protection run (`Suite`/`Harness`, `parse_record`, primitive strategies, `Example` copy, replay-domain rejection, property execution, same-origin shrink, verification replay).
- **T3:** Formatting and clippy on touched crates (`cargo fmt --all -- --check`, `cargo clippy -p archon --all-targets -- -D warnings`).
- **T4:** Finalize `CHECKPOINT.md`, create walkthrough + handoff records for `P1`–`P4`, tag `testing-p0-stable` locally.
