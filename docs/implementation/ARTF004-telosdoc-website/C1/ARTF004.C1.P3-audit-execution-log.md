# ARTF004.C1.P3 audit execution log

Updated 2026-10-26 while continuing work on `main`.

The full audit and its requirements are recorded in
[`ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md`](ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md).
For current continuation priorities and exact next steps, see
[`ARTF004.C1.P3-continuation-handoff.md`](ARTF004.C1.P3-continuation-handoff.md).
This log tracks implementation and focused verification without replacing the
checkpoint or the audit.

## Scope and priority

The accepted task is to preserve the audit in the repository, address its
requirements, and make the toolchain Universe build and publish its own
Telosdoc site. Existing repository evidence confirms the reserved namespace
authority fix is present on `main`; the remaining reported Universe failure
occurs after manifest validation, during semantic compilation. The committed
`artifacts/universe.telosc` still lacks `PRESENTATION`.

The audit's contract is V1-only: no compatibility obligation exists for an
older `PRESENTATION` representation. Implementation should therefore make the
rich representation canonical rather than retain records-only and rich paths.

## Verification ledger

| Check | State | Result |
|---|---|---|
| Continuation handoff | PASS | Added `ARTF004.C1.P3-continuation-handoff.md` and linked it from the checkpoint and this log; `git diff --check` passed. |
| `nanoid` runtime target | FAIL / OPEN | `target/debug/archon test --toolchain . --manifest-path packages/nanoid/Archon.toml --test runtime` passes package check but fails test compilation. Diagnostics include inaccessible `rawSlice` member calls in alphabet tests and unresolved `NanoId` in typed-ID tests. The failure is recorded; no source fix was applied in this continuation. |
| Repository state and branch | PASS | Clean `main` at `7eafcb17f` before recording this handoff. |
| `universe` package name behavior | FAIL / OPEN | The current authority check distinguishes the compiler Universe root from ordinary packages, but ordinary packages named `universe` are still rejected. This conflicts with the active user requirement; Archon must accept the package name and must not emit a reserved-package-name diagnostic. |
| Focused variadic alias semantic test | PASS | `cargo test -p phalcom-semantic --test semantic ordinary_variadic_data_rejects_remainder_syntax_with_user_diagnostic -- --nocapture`; expected `AnnotationUnsupported` diagnostic, with no publication failure. |
| Public member visibility regression | PASS | Nine focused documentation tests pass after filtering fields and callables by semantic visibility under Public retention. |
| Overloaded selector anchor regression | PASS | The same nine focused tests pass; callable anchors now include complete selectors. |
| Telosdoc focused semantic module | PASS | `cargo test -p phalcom-semantic --test semantic semantic::documentation:: -- --nocapture`: 9 passed, 0 failed. |
| Universe artifact presentation regression | INTERRUPTED | The test-profile build took 12m32s; the single canonical bootstrap case then ran for 11 minutes without output. Stopped it when cgroup memory reached 8.48/8.59 GB while the Universe artifact build was also active. |
| Universe PRESENTATION projection | PASS | `cargo check -p phalcom-core` succeeds with public Universe API/docs projection and preservation through full artifact lowering. |
| Universe site from source root | NOT RUN | `archon check --toolchain . --manifest-path packages/universe/Archon.toml` ran for 11 minutes using about 1 GB RAM without output, then was interrupted. It did not immediately report the old reserved-name error; the semantic identity issue remains unresolved. |
| Regenerated `artifacts/universe.telosc` | INTERRUPTED | First incremental build exposed that Universe reader capability validation rejected PRESENTATION; that policy is fixed and `telos` rebuilt. The retry ran 8m31s and was stopped at 8.16/8.59 GB cgroup memory without output. It needs a memory-bounded rerun or diagnosis. |
| React renderer dependency setup | BLOCKED | `pnpm install --frozen-lockfile` rejected locked `unplugin@3.5.0` under the active minimum-release-age policy. No dependency policy or lockfile change was made. |
| Universe source check | INTERRUPTED | Same Archon check run above; it made no diagnostic before the 11-minute cutoff, so the semantic identity failure has not yet been reproduced as a compiler message. |
| Universe documentation generation | NOT RUN | Requires resolving Universe source compilation and emitting `PRESENTATION`. |

## Findings carried forward

- API IDs and relationship endpoints currently use display strings.
- Public retention checks declaration visibility but does not consistently
  filter members.
- Callable member anchors use base names and can collide for overloads.
- The rich bundle path drops documentation directives and examples and bypasses
  semantic prose-link resolution.
- API presentation inventory, signature structure, relationship data, bounded
  decoding, and deterministic ordering remain incomplete as detailed in the
  attached audit.
- The committed `artifacts/universe.telosc` has no `PRESENTATION` section yet;
  the working builder now emits one, pending regenerated-artifact verification.

Update this ledger as each focused test is run and each finding is fixed,
verified, or explicitly deferred.

## Package stabilization matrix (continuation)

The user also requested build/run verification for the following Telos
packages. Each command must stay targeted to one package and its runtime test
target; update results as they finish.

| Package | State | Result |
|---|---|---|
| `slotmap` | FIX IN PROGRESS / TEST PENDING | Passing the publishing context into recipe generation alone did not resolve the mismatch. Full builds now reuse the final-identity `CompiledProgram` for executable capture and no longer perform an earlier duplicate lowering during package-image capture. `cargo check -p phalcom-core` passed; Archon rebuild and runtime regression rerun are pending. |
| `nanoid` | CHECK PASS / RUNTIME PENDING | Renamed private data storage components to `rawSymbols`, `symbolCount`, and `rawValue` to avoid generated getter conflicts; `archon check --toolchain . --manifest-path packages/nanoid/Archon.toml` passed with no diagnostics. Runtime target still needs rerun. |
| `uuid` | CHECK PASS / RUNTIME PENDING | `archon check --toolchain . --manifest-path packages/uuid/Archon.toml` passed with no diagnostics. |
| `parse` | CHECK PASS / RUNTIME PENDING | `archon check --toolchain . --manifest-path packages/parse/Archon.toml` passed with no diagnostics. |
| `snowflake` | CHECK PASS / RUNTIME PENDING | `archon check --toolchain . --manifest-path packages/snowflake/Archon.toml` passed with no diagnostics. |
| `telogue` (`prolog` manifest name) | RESULT UNKNOWN / RERUN | The check after changing mutable-field constructor calls to positional form exited while this session was handing off, but its result was not captured. Earlier diagnostics included unknown constructor labels (`clauses`, `position`), unresolved `nodes`, and a return mismatch in `term-order.ph`; rerun and capture output before treating the change as fixed. |
| `toml` | CHECK PASS / RUNTIME PENDING | `archon check --toolchain . --manifest-path packages/toml/Archon.toml` passed with no diagnostics. |
| `numerics` | NOT RUN | — |
