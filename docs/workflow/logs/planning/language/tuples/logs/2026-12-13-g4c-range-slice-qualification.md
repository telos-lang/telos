# G4c (handoff G6): RangeSlice qualification continuation

Worktree: `feat/const-data`, HEAD `9d52792c5`; implementation commit `b44114080`. The supplied handoff described a dirty tree at `18ddd36ad`. The live tree was clean at entry and already contained the production changes. This continuation edits test fixtures only; no production verifier, Universe source, native surface or artifact changes.

## Corrections and coverage

`telos-core/tests/core/modules/package_chain.rs`:

- Select the plain `Integer(2)` producer for the literal endpoint test. Redirect only the selected instruction's constant reference to `1`; shared constant recipes remain unchanged.
- Require rejection at both image and prototype encoders for the V43 RangeSlice profile and illegal Symbol key. The prototype encoder refuses these even through `encode_unchecked`, so these cases are encoder evidence, not load-time evidence.
- Exercise the module-constant endpoint case whether the compiler emits a named static load or a folded integer. No silent skip remains. Add selector-identity rejection and check source-free runtime lane sizes, labels and tuple equality.
- Add V68 semantic-wire coverage: both operation/key cross-wirings, `01` and `-0` decimal encodings, wrong signed getter identity, V67 downgrade, and a structurally valid but false slice candidate. The last case must reach intrinsic slice replay after semantic digest recomputation.
- The legacy signed-integer fixture originally expected a later getter-specific diagnostic. Checked-expression mapping authenticates selector identity first (`artifact/validate/tuple_flow.rs`), so the replacement now changes one instruction and asserts the precise checked-producer rejection under Tuple native result authority. No invariant was relaxed.

## Verification

Strict environment: `RUSTFLAGS=''`, `RUST_MIN_STACK=33554432`, `TELOS_DENY_SOURCE_BOOTSTRAP=1`, `TELOS_UNIVERSE_ARTIFACT_STRICT=1`, `TELOS_TEST_G4_ARTIFACT` and `TELOS_TEST_FULL_TELOSC_PATH` both point at the existing repository `artifacts/universe.telosc`. Debug profile; configured `sccache` wrapper retained.

- Final `cargo test -p telos-core --test core stable_tuple_g4c -- --test-threads=1`: 1/1, 8.06 s. The fixture covers 12 original executable cases, selector redirection and seven semantic cases; cases 8 and 12 are encoder rejection, not forged-byte load rejection.
- `cargo test -p telos-core --test core stable_tuple_g4_mandatory_precise_result_survives -- --test-threads=1`: 1/1, 7.05 s after fixing the legacy test expectation.
- Earlier legacy `stable_tuple_g4_`: 18/19; only the now-corrected legacy signed-getter test failed. Final combined `stable_tuple_g4` strict debug run: 23/23, 80.45 s (includes RangeSlice and the G4/G5 mixed tests).
- Previous handoff reports runtime 2/2, calculus 5/5, tuple_slice 3/3; these are inherited evidence, not fresh runs.

Raw logs: evidence (unavailable in this checkout, `evidence/2026-12-13-g45c-debug`).

Status: IMPLEMENTED (inherited production changes), FOCUSED_TESTED for the corrected RangeSlice and legacy mandatory-result fixtures. Overall G4c certification remains open until final broad results are recorded.
