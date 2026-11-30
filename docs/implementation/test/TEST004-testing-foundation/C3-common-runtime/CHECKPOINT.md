---
id: TEST004.C3
category: TEST
program: TEST004
checkpoint: TEST004.C3
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# TEST004.C3 — Common runtime event substrate

## Objective and boundary

Add common run/test-instance identities, a typed event stream, and explicit
seed-bearing test context to `testkit`, with lifecycle validation and a legacy
sentinel adapter. This checkpoint owns the semantic model and transitional
`Suite`/`Harness` projection. Archon transport, compiler-issued `TestId`, static
registration, artifact catalogs, selection, and runtime entry authority remain
later checkpoints.

## Plan ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| [TEST004.C3.P1](TEST004.C3.P1-common-test-events.md) | Run/instance identity, typed events, per-instance lifecycle, and legacy rendering | IN_PROGRESS | SUBSTANTIAL | UNVERIFIED | Source implemented (`TestEvent`, `TestEventStream`, legacy adapter); current-head testkit count not yet recorded |
| [TEST004.C3.P2](TEST004.C3.P2-test-context.md) | Pass host run identity and seed context through context-aware suite cases | IN_PROGRESS | SUBSTANTIAL | UNVERIFIED | Source implemented (`TestContext`, `Suite.caseWithContext`, `Harness.runWithIdentity(seedRoot:laneOrdinal:)`, keyed streams); Archon does not yet supply the context |

## Established invariants

- Existing `TestId`, `TestOutcome`, and `FailureOrigin` remain the P0 semantic
  inputs; this checkpoint does not freeze their transitional source-derived
  representation as compiler identity.
- A test instance has one start, may have output/attachments/progress while
  active, and has exactly one terminal event.
- Event streams may interleave instances while preserving each instance's
  lifecycle.
- Sentinel text is rendered from typed events; it is not the new event model.

## Active plan and next action

`TEST004.C3.P1` is active. Implement and exercise the common typed event model
in `packages/testkit`, preserving existing harness compatibility. P2 supplies
the explicit test identity and seed input required by Hypothesis stream
derivation. Runtime cancellation, output/attachment sinks, cleanup, and Archon
transport remain later work.

## T1 compiler checks for `@test` (2026-11-20, `9352f2227`)

`telos-semantic` now rejects wrong-shape `@test` methods at compile time
(`testing.illegal_test_target`, `testing.registration_key_conflict`). Marker
identity is path `registration` + name `test`; `@test` stays a library
attribute and the artifact format is unchanged. `TestDescriptor.rejection`
stays as a defensive check. Verified by `archon` vertical
`a_wrong_shape_test_method_is_rejected_at_compile_time` (compile failure exits
non-zero; observed 65) and testkit (48 passed). T2 (`RuntimeTestCatalog`,
compiler-issued `TestId`) not started.

## T2 runtime test catalog prototype (2026-11-20)

`.telosc` gains an optional `TEST_CATALOG` section (`telos-compiler-artifact/src/test_catalog.rs`)
holding compiler-issued `TestId`s and private entry targets for every `@test`
method. `archon test --catalog` lists it from the built artifact without loading
the program (vertical `the_test_catalog_lists_tests_without_running_any_body`).
Not done: runtime verification of entry ids, plans (T3), spans/tags/policy,
generated execution adapters.

## T3 pre-run plans prototype (2026-11-20)

`archon test` now plans from the artifact's `TEST_CATALOG` before launch:
`--filter`/positional filters and the new `--id <TestId>` select catalog tests,
stale plans are rejected against the artifact about to run, and deselected tests
reach testkit as `ARCHON_TEST_DESELECT` so they never start. Verified by vertical
`a_plan_from_the_catalog_keeps_deselected_tests_from_starting` and
`archon::test_plan` unit tests. See `migration.md` §5 for the gaps (name-based
runtime matching, no runtime id verification, no tag/kind/shard selectors).

## Interim library registration and assertions (2026-11-20)

Library-only, no compiler change; the compiler-assisted T1/T2 path in
`docs/implementation-spec/architecture-history/testing/candidate-spec-migration.md` supersedes discovery later.

- `testkit.registration`: `data test()` attribute (class methods only; module
  functions cannot carry attributes), `TestDescriptor`, `TestCatalog.discover`.
  Discovery reads `Behavior.methods` and `attributes<test>()`, instantiates
  nothing and runs no bodies. Cases build a fresh receiver and invoke through
  `DynamicMethod.invoke`. Shape violations are descriptor rejections, not runs.
  Limits: alphabetical order, directly declared methods only, `Dynamic`
  parameter, TestId from class and method names (not compiler-issued).
- `testkit.assertions`: `expect`, `expectEqual`, `fail` overloads with explicit
  or sentinel `SourceIdentity`; automatic capture needs the compiler.
- `Harness.runWithIdentity(..., filter:)` selects `suite::case` substrings
  before execution. Archon has no channel to pass a filter into an artifact
  (no env/args primitive), so `archon test` still filters after execution.

Evidence: `archon test --manifest-path packages/testkit/Archon.toml` passed 40,
0 failed on the real tree.

## Host variable channel (2026-11-20)

`System.hostVariable(_ name: String) -> Option<String>` is the one native
primitive that lets Archon hand a test artifact host-owned inputs. The VM holds
a read-only string map that the embedder fills before running (ADR-0019 floor
amendment, +1 binding, 310 -> 311; `telos-native-surface` regenerated and
`artifacts/universe.telosc` rebuilt).

- Archon sets `ARCHON_TEST_FILTER` (a leading `<target>::` qualifier is
  stripped; a filter that only matches the target name is not forwarded).
- `Harness.hostFilter` reads it and the default `runWithIdentity` overload
  applies it, so `archon test <filter>` now excludes cases before execution.
  Evidence: `archon test ... "legacy.filter_selection"` reports 1 passed,
  0 filtered out (excluded cases never ran or reported). A filtered run that
  selects nothing is no longer a crash.
- Archon also sets `ARCHON_TEST_RUN` (`archon:<target>`), `ARCHON_TEST_SEED`
  (from `--seed <i64>`, absent otherwise) and `ARCHON_TEST_LIST` (from
  `--list`). `Harness.runFromHost` builds the run identity and root seed from
  them (lane ordinal 0) and, in list mode, prints one `suite::case` per line
  without starting any case. Seed parsing is hand-rolled (`parseSeed`) because
  `Int.parse` currently fails at runtime: "detached module function
  `rawParse(_,_)` in `universe:int` is unavailable" (pre-existing, not fixed).
- Source-lane identity: `archon/src/test_identity.rs` defines `TestLane` and
  `TestIdentity` (Rust mirror of `identity.telos::TestId`). `SourceTestId`
  normalizes into it (`identity()`); source filtering, `plan_source_fixtures`
  and `archon test --list --lane source|all` use it, so planning and filtering
  share one name scheme (`<package>::source::<group>/<name>`). Execution stays
  separate. `SourceOutcome` still maps through `TestOutcomeKind`; a typed
  `TestEvent` mirror for the source lane is not built.
- Direct event transport: new primitive `System.hostEmit(channel, payload) -> Bool`
  (ADR-0019 floor amendment +1, 311 -> 312; VM `HostEventSink`, installed with
  `VM::set_host_event_sink`; `false` when the host installed no sink). The
  channel is separate from program output, so a program cannot spoof events by
  printing. `testkit` `EventWire` encodes `TestEvent`s as tab-separated `v1`
  payloads (kind, run, suite, case, ordinal, detail; escaped); `Harness.run` and
  `Harness.runFromHost` deliver run/test/terminal events over `test-event` when a
  sink exists and otherwise fall back to the `##archon-test` sentinel, which is
  now only a compatibility adapter. Archon's `EventChannel` decodes them into
  `CaseRecord`s with `TimedOut`, `Crashed` and `Cancelled` statuses, reported as
  `TIMEOUT`/`CRASH`/`CANCELLED` and counted as failures. Evidence: testkit run
  produced 98 events for 48 cases. Explicit `runWithIdentity(...)` calls stay
  local (no channel) so a nested `Harness` in a test never leaks events.
- Timeout and crash detection (Archon-side supervision, `archon/src/supervise.rs`):
  the VM can only be stopped as a whole, so Archon uses the event channel to
  find the in-flight case (a `test_started` with no terminal event). A watchdog
  cancels the VM through `ExecutionCancellation` when one case exceeds
  `--timeout <secs>` (default 120, `0` disables); a VM fault, host panic or
  escaped error ends the run the same way. Archon records that case as
  `TimedOut` (`TIMEOUT`, phase `body`), `Crashed` (`CRASH`, `panic`/`abort`/
  `host-failure`) or `Cancelled`, then restarts the target with
  `ARCHON_TEST_EXCLUDE` listing every finished and the offending case, so the
  remaining cases still run. Evidence: a hang case reports `TIMEOUT`, one restart,
  and the cases around it pass (`vertical` test). Limits: only guest code is
  interrupted (a stuck native call is not), timeouts are always attributed to
  the body phase, a restart re-runs the target's top-level code, and the crash
  path is covered by unit tests only because no Telos program triggers a VM
  fault (a stack overflow is an ordinary catchable error and reports `FAIL`).
- Still open: output/attachment/progress events are not carried, failure detail
  is the rendered message only, and `TestId` namespace-level run identity per lane
  ordinal is not host-supplied.

Evidence: testkit 48 passed, hypothesis 75 passed, `archon --test workspace`
8 passed. Known baseline failures not caused by this change:
`floor_census_matches_installed_bindings` (unrelated drift in both directions),
six other `--test core invariants` cases, and `archon` lib
`lockfile::tests::v1_lockfile_roundtrips_deterministically`.
