# Handoff: weave as the Telos test-double layer

Written 2026-11-20 on `next` at `ff67c633e`. Nothing from this work is pushed.

## Goal

Make `packages/weave` (`weave.testing`: `Spy`, `Stubbing`, `Tape`/`Replay`) the typed test-double layer for Telos package tests, on top of `packages/testkit`. This is spec stage T8 (`docs/implementation-spec/architecture-history/testing/candidate-spec-migration.md` §10, `test-doubles.md`) and the doubles half of Hypothesis H8. slotmap and telogue are the reference suites to migrate.

## Done

| Phase | Result | Evidence |
|---|---|---|
| 0. Unblock weave | The old proxy-creation blocker is gone (`UnportableProxyCreation` no longer exists; portable `PortableProxyCreationSiteV1` rows landed). `archon check` is clean on all 7 weave targets, `archon build` succeeds, `archon test` runs 87 cases: 86 pass, 1 times out (G-6). | `packages/weave/scripts/probe.sh check`; `archon test --manifest-path packages/weave/Archon.toml` |
| 1. testkit assertions | `ff67c633e` adds `expect(_, message:)`, labelled `expectEqual`, `expectNotEqual`, `expectContains`, `expectRaises` (each with a `site:` form and a sentinel-site form) plus five tests. weave's and slotmap's `Test` classes now delegate to them. Call sites unchanged. | testkit 54 passed, slotmap 3, weave 86 + the timeout |

## Next

- **Phase 2. Split `weave.testing`.** General, exported: `CallLog`, `Spy`, `Stubs`, `Stubbing`, `Tape`, `Recording`, `Replay`, `Divergence`. Weave-specific, keep private: `Accounts`, `Teller`, `Shape`, `Flaky` and the rest of `src/testing/fixtures.telos`. Add an adapter turning a `Divergence` or spy-expectation failure into a testkit `AssertionRaised` with structured operands.
- **Phase 3. Migrate suites.** weave first (drop `tests/src/support/test.telos` once call sites use testkit directly, optional), then slotmap (add `weave` under `[dev-dependencies]`), then telogue. telogue (package `prolog`) is print-only: add `testkit` and `weave` dev-dependencies and turn `tests/runtime/src/main.telos` into a `Harness` with one `Suite` per module.
- **Phase 4. Roll out** to the other testkit users (`toml`, `parse`, `semver`, `uuid`, `nanoid`, `state`, `snowflake`, `measure`); add a `scripts/test.sh` lane for package tests; update `docs/workspace-layout.md` and the testkit and weave READMEs.

## Constraints

- Dependency direction is `weave -> testkit` (dev). testkit and hypothesis must never import weave.
- Cargo: `-j 2` and `RUST_TEST_THREADS=2` (max 4). Never run `cargo fmt`.
- Do not edit `telos-core` from weave work (weave handoff rules).
- `String == String` does not type-check today; use `not (a != b)` in tests (G-7).
- Weave docs are stale: `packages/weave/README.md` still says "does not yet build", and blockers 2 to 5 in `packages/weave/probes/README.md` were not re-probed individually. Refresh both before relying on them.

## Open testing-foundation items (not started here)

testkit: compiler-issued `TestId` and source capture (T1/T2/T5), runtime entry-id verification (T3), `RegistrationDerive` migration (T4), output/attachment/progress events, JSON/JUnit, sharding, watch (T6), source-lane typed events (T7), legacy removal gate (§11). Hypothesis: H4 `@property` registration, H5 `Arbitrary`, H6 replay persistence, H7 coverage and targeted search, H8 stateful testing; unreachable health failures (`SizeGrowth`, `NoBaseBranch`, `PersistedIncompatible`); shrink passes for reordering, branch-switch redraw and joint byte/int shrinking. The C2 and C3 ledgers still say `UNVERIFIED` and quote old counts (testkit 48, hypothesis 75; measured now 54 and 83).

## Known failures on this branch

See [docs/tasks/evidence/imported/failures/2026-11-20-gate-partial-run.md](../../../tasks/evidence/imported/failures/2026-11-20-gate-partial-run.md). Summary: 6 `telos-compiler-artifact`, at least 82 `telos-semantic`, 1 lockfile, 3 doc-build (environment), 1 toolchain-selection, 1 floor-census, `cargo doc -D warnings` for `archon` and `telos-core`, and the weave stress timeout. No baseline comparison was run, so none is marked pre-existing. The gate (`scripts/verify.sh`) has not passed.
