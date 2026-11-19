# TEST004.C1.P4 Walkthrough (Certification)

## Implemented
- `packages/hypothesis/tests/runtime/src/integration/certification-test.telos`: `P0-X1`..`P0-X4` certification cases.
- `archon/tests/source_tests.rs`: `P0-X5` certification test.

## Verified
- `testkit`: **14 passed, 0 failed**.
- `archon`: `source_test` **7 passed**, `source_tests` **4 passed**, `harness` **3 passed**, `diagnostics` **3 passed**, `clippy -p archon --no-deps --all-targets -- -D warnings` **0 errors**.
- `hypothesis`: `archon check` **0 errors**; runtime execution `BASELINE_BLOCKED` on pre-existing `Strategy.draw` `.telosc` lowering.
