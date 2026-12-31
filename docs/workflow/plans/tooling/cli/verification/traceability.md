# Verification traceability matrix

This matrix ties architecture requirements to executable evidence.

| Requirement | Patch | Required evidence |
|---|---|---|
| CLI manifest names real tests | C0 | tree/manifest inspection + archon test |
| decoder public API is coherent | C0 | package check + arity tests |
| scanner stays within semantic budget | C0 | package check under normal budget |
| argv is per-VM | C1 | two-VM isolation unit test |
| native argv backing is preserved | C1/C3/C4 | OsString / Unix invalid-UTF8 tests plus platform tests |
| guest text argv works | C2 | System.args runtime fixture |
| guest exact argv works | C2 | System.argsBytes exact projection fixture |
| telos run strips host args/delimiter | C3 | driver + runtime integration |
| Archon run strips host args/delimiter | C4 | standalone/workspace integration |
| host and guest usage errors stay distinct | C5 | driver/subprocess assertions |
| real Cli<T> yields typed value | C5 | end-to-end fixture |
| help/version succeed | C5/C6 | stdout + status assertions |
| guest usage failure gets agreed status | C6 | subprocess status |
| System.exit does not kill embedder | C6 | in-process VM test |
| derived behavior equals manual | C7 | differential corpus |
| passive attribute cannot synthesize evidence | C7 | spec/semantic negative tests |
| static schema is source-free | C8 | artifact-only inspect |
| CLI schema codec is bounded | C8 | count/depth/allocation rejection tests |
| registration identity remains non-capability | C9 | invalid identity fails before invocation |
| exact registered arm is invoked | C9 | overload/arm tests |
| aliases/globals/env project consistently | C10 | schema+parse+help+completion+artifact tests |
| tooling does not initialize guest | C11 | source-denied/no-execution tests |

## Core runtime-readiness gate

C0-C6 must all pass:

~~~text
packages/cli check                 PASS
packages/cli runtime test          PASS
VM launch-context tests            PASS
System argv tests                  PASS
telos run argv tests               PASS
archon run argv tests              PASS
typed CLI executable fixture       PASS
exit-status subprocess tests       PASS
~~~

## Evidence recording rule

For each completed checkpoint update STATUS.md with:

~~~text
date
branch HEAD
commands
pass/fail counts
first failure when blocked
files changed
known unrun suites
~~~

Never turn "not run" into "assumed pass".

## Planning-work verification

A planning-only revision is verified structurally by:

- reading the live branch before writing;
- checking named source paths/symbols against that branch;
- ensuring every linked patch document exists;
- creating one tree from the exact live parent;
- updating the branch non-force with expected parent;
- reading the resulting branch/files back.

This structural verification does not substitute for compiler/runtime tests, which require implementation changes and an execution environment.


## Additional traceability rows

| Requirement | Owning patch | Evidence |
|---|---|---|
| overloaded decoder is the canonical package API | C0 | root `.telos` export + builder/tests compile for arities 2-8 |
| tests development world uses real root | C0 | manifest spec/default + executed test target |
| host-native argv survives before guest projection | C1/C3/C4 | `OsString` invalid-UTF8 Unix tests |
| Rust internal OsString representation is not used as ABI | C2 | platform-specific projection tests/spec references |
| native descriptors match System source | C2 | floor/source census and exact generic return types |
| requested exit is non-error execution termination | C6 | no Guest/Resource/Fatal classification; host observes status |
| requested exit is non-catchable | C6 | `Block.on` negative test |
| exit `ensure` semantics are explicit | C6 | accepted rule + focused test |
| runtime shutdown owners reused exactly once | C6 | reactor/resource instrumentation tests |
| CLI_SCHEMA tag/capability are symmetric | C8 | malformed container tests in both directions |
| CLI_SCHEMA uses bounded shared allocation budget | C8 | over-limit decode tests |

## Integration receipts on 849ef0e79

| Area | Verification command | Result | Notes |
|---|---|---|---|
| CLI package suite | `archon test --toolchain . --manifest-path packages/cli/Archon.toml --offline` | PASS (`680 passed, 0 failed, 0 skipped`) | Archon aggregate count across 17 discovered targets including `duplicate_registration_fixture` and `dispatcher_test` |
| C9 registration authority unit tests | `cargo test -p telos-core --lib primitive::module::tests` | PASS (`2 passed, 0 failed`) | Covers nested `Forwarded`, `DerivedConditional` `Template`, missing `REGISTRATION_ENTRIES_V1`, wrong module/decl, forged/empty witness |
| M7 `Publish` evidence merge unit test | `cargo test -p telos-semantic --lib static_eval::machine::terminal_outcome_tests::publish_merges_root_hook` | PASS (`1 passed, 0 failed`) | Covers inheritance, deduplication, and fail-closed `AttributeContextMisuse` on conflicts |
| Dispatcher suite | `archon test --toolchain . --manifest-path packages/cli/Archon.toml --test dispatcher_test --offline` | PASS (`39 passed, 0 failed, 0 skipped`) | Verified after C9 `bind_registered_unary` hardening (`/tmp/cli-c9-harden.log`) |
| Registered example | `archon run --toolchain . --manifest-path packages/cli/examples/registered-commands/Archon.toml --offline -- greet --name Telos` | PASS (`Hello, Telos`, exit `0`) | Strict closed-evidence, non-forwarded witness, and exact artifact witness identity checks intact |
| CLI derivation plan | `cargo test -p telos-semantic --lib cli_derive_plan` | PASS (`3 passed, 0 failed`) | Source-ranged diagnostics verified |
| Artifact manifest | `cargo test -p telos-semantic --lib artifact_manifest_covers_every_snapshot_field` | PASS (`1 passed, 0 failed`) | |
| Artifact crate | `cargo test -p telos-compiler-artifact --lib` | PASS (`82 passed, 0 failed, 1 ignored`) | Includes `CLI_SCHEMA` V2 and `registration_entries_v1` codec |
| Shared tooling | `cargo test -p telos-cli-tooling --lib` | PASS (`10 passed, 0 failed`) | Covers diff renames/narrowing, escaping corpus, nested Fish options, Markdown/man escaping, hidden suppression |
| LSP CLI completions | `cargo test -p telos-lsp --test integration cli_attribute_completion` + `unrelated_attribute_prefix` | PASS (`3 passed, 0 failed`) | Covers prefix filtering, unrelated attribute exclusion, and `didChange` invalidation |
| Normative process/env spec | `docs/spec/universe/process.md` + Sloptrim | PASS (`clean`, score `13`) | Linked from `docs/spec/README.md` and `docs/spec/toolchain/telos-cli.md` |
| Workspace clippy | `cargo clippy --workspace --all-targets -- -D warnings` (`/tmp/cli-clippy.log`) | FAIL (exit `101`, 3 lint errors reached) | `telos-ast` `items after a test module` (1); `telos-compiler-artifact/src/cli_schema.rs` `field_reassign_with_default` (2) |
| Graphify update | `graphify update .` (`/tmp/cli-graphify2.log`) | PASS (exit `0`) | Rebuilt `177259 nodes, 311845 edges, 12693 communities` |
| Source-free inspection, diff & registered invocation | `sh docs/workflow/plans/tooling/cli/verification/source-free.sh` | PASS (exit `0`) | Covers inspection, completions, docs, parity, cross-artifact JSON diff, and source-free `Hello, Telos` invocation |
| Source-free registered invocation | `telos run --universe artifacts/universe.telosc --with-artifact cli.telosc reg.telosc -- greet --name Telos` (temp source deleted) | PASS (`Hello, Telos`, exit `0`) | Emits `CLI_SCHEMA` v2 (`171 B`) and `REGISTRATION_ENTRIES_V1` v1 (`530 B`); validates exact witness identities |
| Graphify update | `graphify update .` | PASS | Rebuilt `177229 nodes, 311759 edges, 12831 communities` |
| M9 checks & builds | `archon check` + `archon build` across `cli`, `semver`, `uuid`, `manual-cli`, `derived-cli`, `registered-commands` | PASS (12/12 exit `0`) | |
| M9 launchers | `manual-cli --help`, `derived-cli --help`, `derived-cli greet`, `derived-cli status`, `registered-commands greet`, `semver parse 1.2.3`, `uuid --count 1` | PASS (7/7 exit `0`) | |
| `packages/semver` tests | `archon test --toolchain . --manifest-path packages/semver/Archon.toml --offline` | PASS (`28 passed`) | |
| `packages/uuid` tests | `archon test --toolchain . --manifest-path packages/uuid/Archon.toml --offline` | FAIL (1 pre-existing fixture error) | `Option<UUIDVersion>::None` fixed; remaining failure is `Set(size=0) does not understand 'add(_)'` in `representation::metadataAndOrdering()` |
| `packages/toml` | Inherited baseline | BLOCKED (unrelated) | Existing `packages/parse` generic inference conflicts |
| Diff hygiene | `git diff --check` | PASS (exit `0`) | |
| Sloptrim (`command-registration.md`, `QUESTIONS.md`) | `python3 .agents/skills/sloptrim/scripts/detect.py <file>` | PASS (`clean`, scores `11` and `13`) | |

Not yet run / incomplete: resolving the workspace `clippy` lint errors logged in `/tmp/cli-clippy.log` (stopped at `telos-ast` and `telos-compiler-artifact`), LSP hover/navigation tests beyond completion/invalidation, and unchanged inherited baselines (`packages/uuid` `Set::add`, `packages/toml` `packages/parse`, workspace `cargo fmt --all`).

## Consolidation candidate receipts, 2026-12-23

The [receipt directory](receipts/2026-12-23/) contains the current command
output. The branch was dirty at HEAD `e253347969913233a515d227e84ec570381784a8`.
The following decisions refer to the [Q1–Q16 summary](../QUESTIONS.md).
Evidence from earlier runs retains its historical scope.

| Question | Owner and evidence | Scope |
|---|---|---|
| Q1 | `vm/launch_context.rs` tests for argument ordering and Unix bytes | Source contract and historical platform tests |
| Q2 | `ProgramLaunchContext`, `env_policies_are_isolated_per_vm` | Source contract and historical VM tests |
| Q3 | `packages/cli/src/decoder.telos`, package runtime target | Current package pass |
| Q4 | `packages/cli/src/cli.telos`, derived example | Current source-free build and historical launch tests |
| Q5 | `docs/spec/universe/process.md`, `docs/spec/toolchain/telos-cli.md` | Historical exit-status tests |
| Q6 | `cli_derive_plan.rs`, `cli_schema.rs`, package runtime target | Current package and artifact E2E checks |
| Q7 | `telos-cli-tooling/src/diff.rs`, schema codec | Current tooling tests and artifact diff |
| Q8 | `packages/cli/src/cli.telos`, `scanner.telos` | Current package pass |
| Q9 | `QUESTIONS.md` | Response-file expansion deferred |
| Q10 | `cli_derive_plan.rs`, `cli_derive.rs`, `cli_schema.rs` | Current package and source-free checks |
| Q11 | `primitive/module.rs`, `dispatcher.telos` | Current dispatcher and source-free invocation |
| Q12 | `completions.rs`, `jsonrpc_completion.rs` | Current tooling and LSP completion tests |
| Q13 | `QUESTIONS.md` | Large-CLI benchmark deferred |
| Q14 | `packages/cli/src/scanner.telos`, package scanner tests | Current package pass |
| Q15 | `docs/spec/universe/process.md`, VM exit tests | Historical exit tests and current process contract |
| Q16 | `telos-compiler-artifact/src/cli_schema.rs`, `section.rs` | Historical codec tests and current source-free inspection |

The current full package target passed 40 tests. The focused dispatcher and
derivation differential targets each passed 40 tests. The tooling library
passed 10 tests. The LSP completion filter selected 3 passing tests. The
expanded source-free script passed, including the breaking-change diff.

Project-backed LSP hover, definition and edit invalidation remain unverified.
The [reproducer patch](lsp-hover-reproducer.patch) reaches a shared semantic
publication error before the hover assertion. Workspace Clippy exited 101. Focused CLI tooling Clippy passed.
The [lint log](receipts/2026-12-23/clippy.log) records the reached errors.
A clean-parent comparison has not established whether all errors are baseline.

The `uuid` example suite exited 1 on the previously recorded `Set::add`
failure. The `toml` suite exited 134 with a stack overflow before producing
test results. The cause of that abort remains unclassified. Both receipts
are retained with the other current results.
