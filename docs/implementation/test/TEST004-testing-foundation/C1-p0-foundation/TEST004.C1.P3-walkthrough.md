# TEST004.C1.P3 Walkthrough (Lane C — Archon Source Fixtures)

## Implemented
- `archon/src/source_test/marker.rs`: `/*@name*/` parser with `telos_test_support::MarkedSource` conformance test.
- `archon/src/source_test/fixture.rs`: `fixture.toml` (`deny_unknown_fields`, P0 `[[assert]]` rejection) and pre-compile `discover_fixtures`.
- `archon/src/source_test/matcher.rs`: pure wording-independent `match_fixture` (`WrongCode`, `WrongSpan`, `MissingDiagnostic`, `UnexpectedDiagnostic`, `MissingRelated`, `WrongRelatedSite`, tolerances, warning policy).
- `archon/src/source_test/materialize.rs` & `extract.rs`: `TempDir` package materialization and in-process `BuildAction::Check` unwrap of `ProgramSemanticDiagnostics` (no stderr parsing).
- `archon/src/source_test/outcome.rs` & `archon/src/cli.rs`: `TestOutcomeKind` mirror with cross-check against `packages/testkit/src/outcome.telos`, `--lane runtime|source|all`.
- `archon/tests/source_fixtures/` & `archon/tests/source_tests.rs`: 5 dogfood/pass fixtures + `P0-X5` + `D-G9` guard.

## Verified
- `RUSTFLAGS='' cargo test -p archon --lib source_test`: **7 passed, 0 failed**.
- `RUSTFLAGS='' cargo test -p archon --test source_tests`: **4 passed, 0 failed**.
