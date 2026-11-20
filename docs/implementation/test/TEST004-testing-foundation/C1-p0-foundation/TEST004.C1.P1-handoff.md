# TEST004.C1.P1 Handoff

- `packages/testkit` exports `TestOutcome`, `FailureOrigin`, `TestId`, `SourceIdentity`, `AssertionRaised`, `LegacyRenderer`, `Harness`, and `Suite`.
- `OutcomeAdapter.toTestOutcome` in `packages/hypothesis/src/integration/outcome.telos` is the single canonical mapping from `PropertyResult<T>` to `testkit.TestOutcome`.
- `A-G5` (`integration/outcome-mapping-test.telos`) is written and type-checked, awaiting the compiler's `Strategy.draw` `.telosc` lowering fix to execute via `archon test`.
