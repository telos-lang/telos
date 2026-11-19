---
id: TEST004.C1.P3
category: TEST
program: TEST004
checkpoint: TEST004.C1
plan: P3
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
---

# TEST004.C1.P3 — Archon Source Fixture Harness (Lane C / P0.D)

**Owned paths:** `archon/src/source_test/**`, minimal hooks in `archon/src/cli.rs` and `archon/src/lib.rs`, `archon/tests/source_tests.rs`, `archon/tests/source_fixtures/**`.

## Frozen Contracts

See [CHECKPOINT.md](CHECKPOINT.md#frozen-p0-contracts-no-lane-may-deviate) for `DiagnosticCode::as_str()`, anchor coordinates `(line, utf16_character)` matching `MarkerPosition`, and fixture-relative paths.

## Tasks & Commits

- **T1 (`P0-C18`):** `marker.rs` (`/*@name*/` parser + conformance test vs `telos_test_support::MarkedSource`) and `fixture.rs` (`fixture.toml` parser with `deny_unknown_fields`, pre-compile `discover_fixtures`).
- **T2 (`P0-C19`):** `matcher.rs` (pure matcher algorithm, wording-independent, deterministic mismatch ordering, unit tests `D-G3`..`D-G8`).
- **T3 (`P0-C20`):** `materialize.rs` + `extract.rs` (`BuildError::Compile` unwrap chain to `ProgramSemanticDiagnostics`, coordinate normalization) + compile-pass execution (`D-G2`).
- **T4 (`P0-C21`):** Compile-fail execution (`D-G1`, `D-G10`).
- **T5 (`P0-C22`):** `outcome.rs` (`TestOutcomeKind` mirror + cross-check test against `packages/testkit/src/outcome.telos`), `--lane runtime|source|all` in `cli.rs`, report integration (`D-G9`).
- **T6 (`P0-C23`):** Dogfood fixtures for existing semantic diagnostics (`type.binding.initializer_mismatch`, `type.return.mismatch`, `type.generic.constraint_unsatisfied`, related-label fixture, warning-policy fixture).

## Verification

```sh
RUSTFLAGS='' cargo test -p archon --lib source_test
RUSTFLAGS='' cargo test -p archon --test source_tests
```
