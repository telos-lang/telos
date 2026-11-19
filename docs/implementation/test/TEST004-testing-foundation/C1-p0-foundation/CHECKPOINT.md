---
id: TEST004.C1
category: TEST
program: TEST004
checkpoint: TEST004.C1
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# TEST004.C1 — P0 Testing Foundation Checkpoint

## Base Revisions

- `next`: `fd2466582ede311d21550eaa57cb4c5e1a211b4a`
- `origin/next`: `81cb1be47021d3bda9ced95a9b4d7fa596e92560`
- Worktree `testing-p0` (`feat/testing-p0`) `HEAD`: `fd2466582ede311d21550eaa57cb4c5e1a211b4a`
- Spec: `docs/spec/testing/` (note: `MANIFEST.json` says intended `docs/spec/next/testing/`; live tree uses `docs/spec/testing/`).

## Plan Ledger

| Plan | Lane | Scope | Status | Completion | Verification |
|---|---|---|---|---|---|
| P0-C00 | Setup | Baseline re-audit and contract freeze | COMPLETE | IMPLEMENTED | FOCUSED_TESTED |
| [TEST004.C1.P1](TEST004.C1.P1-outcomes-plan.md) | Lane A | P0.A common outcomes and failure identities (`P0-C01`..`P0-C04`) | PROPOSED | NOT_STARTED | UNVERIFIED |
| [TEST004.C1.P2](TEST004.C1.P2-hypothesis-plan.md) | Lane B | P0.B search/discard/health + P0.C strategy combinators (`P0-C05`..`P0-C17`) | PROPOSED | NOT_STARTED | UNVERIFIED |
| [TEST004.C1.P3](TEST004.C1.P3-source-fixtures-plan.md) | Lane C | P0.D Archon compile fixture harness (`P0-C18`..`P0-C23`) | PROPOSED | NOT_STARTED | UNVERIFIED |
| [TEST004.C1.P4](TEST004.C1.P4-certification-plan.md) | Cert | Cross-package certification (`P0-C24`) | PROPOSED | NOT_STARTED | UNVERIFIED |

## Baseline Audit & Deviations (`81cb1be4..HEAD`)

- `git diff --stat 81cb1be4..HEAD -- packages/testkit packages/hypothesis archon docs/spec/testing`: empty (no changes in those paths between `origin/next` and `next`).
- Live-tree deviations from earlier handoff notes:
  1. `packages/testkit/src/.telos` does not exist; `packages/testkit/src/` contains only `suite.telos` (49 lines) and `harness.telos` (62 lines), and `packages/testkit/Archon.toml` has no `[tests]` section.
  2. Spec lives at `docs/spec/testing/`.
  3. Hypothesis tests are `*-test.telos` scripts run by `packages/hypothesis/scripts/run_runtime_tests.py` (one process per file via `telos dev run`), not via `archon test`.
  4. Properties are `(T) -> Bool`; no assertion site exists yet, so P0-X2 uses explicit `SourceIdentity` values carried by a typed assertion error.
  5. `search.telos` currently treats `maxExamples` as an attempt count (`while exampleIndex < maxExamples`).

## Baseline Run Counts (Before P0 Changes)

1. `python3 packages/hypothesis/scripts/run_runtime_tests.py --telos target/debug/telos`:
   - `0 passed, 10 failed, 1 blocked`
   - **Class D baseline failure**: all 10 non-blocked tests fail at compile time with `Compile error: module load error: Module not found: 'hypothesis_tests.blocked.engine.integer_shrink_pass_test'` because `packages/hypothesis/tests/runtime/src/blocked/.telos` exposes `.engine` and `blocked/engine/.telos` exposes `.integer_shrink_pass_test`, while `integer-shrink-pass-test.telos` was moved to `tests/runtime/src/engine/`.
2. `RUSTFLAGS='' cargo test -p archon --lib harness`:
   - `3 passed; 0 failed; 0 ignored; 62 filtered out`
3. `RUSTFLAGS='' cargo test -p archon --test diagnostics`:
   - `3 passed; 0 failed; 0 ignored`

## VERIFY-FIRST Resolutions

| ID | Question | Resolution |
|---|---|---|
| V1 | Runtime type discrimination & `TypeDescriptor` for caught errors | `error is <Class>` works in Telos (`telos-core/tests/core/collections/contract.rs`, `packages/weave/src/intercept/retry.telos`). `value.class.name` returns `String` via `Behavior.name`. Use `ErrorType(qualifiedName: String)` (D12). |
| V2 | Derived `==` on `data` enums with payloads | Not relied upon; `FailureOrigin.sameOrigin` uses explicit `match` on both sides. |
| V3 | Defaulted fields on `data` constructors | Not used (`Settings` uses `Self.defaults`); update `Statistics(...)` and `Settings(...)` constructor call sites mechanically. |
| V4 | Wall-clock / monotonic time in Telos | Available via `universe.time.clock` (`Clock`, `Instant`, `SystemClock.instance`) and `universe.time.testing` (`ManualClock`). Use injectable `Clock` for `DeadlineExhausted`. |
| V5 | `run_runtime_tests.py` cross-package `import testkit` | `run_runtime_tests.py` invokes `telos dev run` with `cwd=packages/hypothesis/tests/runtime`, which resolves `packages/hypothesis/Archon.toml` (`[dependencies] testkit = { path = "../testkit" }`). |
| V6 | Parse/link failures vs semantic codes | Only semantic diagnostics (`ProgramSemanticDiagnostics`) carry `DiagnosticCode`; parse/link failures map to `Failed(ToolFailure)` in P0. |
| V7 | `SourceRange` vs `MarkerPosition` coordinates | `SourceRange` (`telos_common::range::CopyRange<usize>`) is byte offsets `[start, end)`. `MarkerPosition` has `byte_offset`, 0-based `line`, and 0-based `utf16_character`. Convert `SourceRange` to `(line, utf16_character)` using the stripped source text (or compare `byte_offset`). |
| V8 | Unwrap chain `BuildError::Compile` → `ProgramSemanticDiagnostics` | `archon::build::BuildError::Compile { error: Box<PlanExecutionError>, .. }` → `PlanExecutionError::Build(TeloscArtifactError)` or `PlanExecutionError::Incremental(incremental::BuildError::Compilation(TeloscArtifactError))` → `TeloscArtifactError::ProgramExecution(PhError::ProgramCompile(Box<ProgramCompileError::Semantic(ProgramSemanticDiagnostics)>))`. All variants are `pub`. |
| V9 | Existing semantic diagnostics populating `labels` | Yes: e.g. `statement.rs:1116` (`"declared type"` / `"inferred type"`) and `declaration.rs:76` (`"the final member is declared here"`). |
| V10 | `/*@name*/` block comment marker stripping | `MarkedSource::parse` strips `/*@name*/` and computes offsets on the post-strip text, so post-marker columns are exact. |
| V11 | Lifecycle-convention layout | `docs/implementation/test/TEST004-testing-foundation/C1-p0-foundation/` matches `implementation-record-lifecycle-convention.md`. |

## Frozen P0 Contracts (No Lane May Deviate)

```telos
// ---- identity ----
data TestLane { Runtime, Source }                              // lane of execution; not part of a catalog yet
data TestId(lane: TestLane, namespace: String, path: List<String>)
//   Runtime (legacy Harness): lane=Runtime, namespace="" (Archon qualifies with the target), path=[suite, case]
//   Source fixture:           lane=Source,  namespace=<package>, path=[<fixture dir relative to tests/source>…]
//   INTERIM structural identity. Never derived from an artifact. Replaced later by compiler-issued ids.
data SourceIdentity(package: String, path: String, site: String)
//   path = package-relative, never absolute. `site` = stable anchor
//   (declaration path + ordinal, or "line:col" until compiler capture exists). Equality is over all 3 fields.

data TestPhase { Setup, Body, Teardown, Generate, Shrink, Verify }
data CrashKind { Panic, Abort, Signal(_ number: Int), HostFailure, Unknown }   // no platform strings in identity
data ErrorType(qualifiedName: String)    // stand-in until a runtime TypeDescriptor is confirmed (D12)

data FailureOrigin {
  Assertion(_ test: TestId, _ assertion: SourceIdentity),
  Raised(_ test: TestId, _ errorType: ErrorType, _ site: Option<SourceIdentity>),
  TimedOut(_ test: TestId, _ phase: TestPhase),
  Crashed(_ test: TestId, _ kind: CrashKind),
  Explicit(_ test: TestId, _ key: Symbol),
}
impl FailureOrigin { sameOrigin(other: FailureOrigin) -> Bool }   // structural over semantic fields ONLY

// ---- outcome ----
data TestOutcome {
  Passed(_ PassedTest), Failed(_ TestFailure), Skipped(_ SkippedTest),
  TimedOut(_ TimedOutTest), Crashed(_ CrashedTest), Cancelled(_ CancelledTest),
}
```

### Equality Contract (`FailureOrigin`)

| Variant | Participates in identity | Explicitly excluded |
|---|---|---|
| `Assertion` | `TestId`, assertion `SourceIdentity` | actual/expected values, diff, message, generated args |
| `Raised` | `TestId`, `ErrorType`, `site` (equal only if both `Some` and equal, or both `None`) | message, stack text |
| `TimedOut` | `TestId`, `TestPhase` | elapsed time |
| `Crashed` | `TestId`, `CrashKind` | platform text |
| `Explicit` | `TestId`, key `Symbol` | message |

Different variants are never equal.

### Hypothesis → Common Outcome Mapping

| Hypothesis result | `TestOutcome` | Detail variant retained inside `TestFailure` |
|---|---|---|
| `Passed(stats)` | `Passed` | statistics |
| stable `Falsified(value, failure, example, stats)` | `Failed` | `PropertyFalsified(counterexample render, PropertyFailureOrigin, example, stats)` |
| `Flaky(value, example, stats)` | `Failed` | `PropertyFlaky(example, stats)` |
| `GaveUp(health, stats)` | `Failed` | `PropertyGaveUp(HealthFailure, stats)` |
| `Errored(reason, stats)` | `Failed` | `PropertyErrored(reason, stats)` |

`GaveUp` is never `Passed`.

### Compiler-Lane Frozen Contracts

- Stable code = `DiagnosticCode::as_str()` (dotted lowercase string). Never the enum discriminant or rendered text.
- Anchor = `{ file: package-relative path, marker: String }`. Resolved to `(line, utf16_character)` by the marker parser (same coordinates as `MarkerPosition`). Match on **range start**; an optional `to` marker also requires end equality.
- Fixture-relative paths only (no absolute paths in `TestId`, `SourceIdentity`, or anchors).

## Active Plan & Next Action

- Active: Start **Lane A (`TEST004.C1.P1`)**, **Lane B (`TEST004.C1.P2`)**, and **Lane C (`TEST004.C1.P3`)** after tagging `testing-p0-base`.
