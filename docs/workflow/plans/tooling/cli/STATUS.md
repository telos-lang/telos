# Status

> [T0236 — Complete CLI application platform integration](../../../tasks/open/tooling.cli-application-platform.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


## Consolidation candidate verification, 2026-12-23

Worktree `consolidation-candidate`, branch
`candidate/foundational-consolidation-20261216`, HEAD
`e253347969913233a515d227e84ec570381784a8`. The working tree contains
uncommitted changes, so the revision alone does not identify the tested inputs.

**Implementation substantially complete, focused-tested. Release certification
remains blocked.** T0236 stays open. The language, process, artifact and
implementation contracts are linked from [CLI platform architecture](../../../../spec/arch/cli-platform.md).
The [traceability matrix](verification/traceability.md) records the decisions
and verification scope.

The package test manifest now runs each exported test once. The previous
aggregate of 680 included repeated discovery of test modules. The current
single target passed 40 tests. Registered binding now converts stable
identities with the VM's project context. Schema diffing matches unique source
references first and falls back to unambiguous paths and aliases. A change of
parent is reported as breaking even when the command identity survives.

The expanded source-free check passed for both tools, including a breaking
change between two versions of the same target and source-denied registered
invocation. Three LSP completion tests passed. A project-backed hover and
navigation probe could not reach its assertions because semantic publication
failed with `linked module prerequisite is missing for semantic source ModuleId
{ project: Universe, path: any }`. The attempted test is preserved as a
[reproducer patch](verification/lsp-hover-reproducer.patch) and was removed
from the normal suite after the failure. Its diagnostic came from temporary
worker logging, which was removed after diagnosis.

Workspace Clippy exited 101 on errors across the workspace, including 114 in
the `telos-semantic` test build. The tested tree is dirty, and a clean-parent
comparison was not performed. The `uuid` test again failed on `Set::add`. The `toml` test aborted with a
stack overflow before reporting test results. These package gates remain
open outside the CLI implementation scope. See the [receipts](verification/receipts/2026-12-23/)
for commands and output.

### Remaining release work

1. Resolve or formally classify the shared semantic publication failure.
   Apply the reproducer patch in a suitable checkout and verify hover,
   definition and edit invalidation after publication succeeds.
2. Resolve the workspace lint gate with its owning changes, or formally revise
   the release scope. Re-run the named gate after the relevant changes.
3. Retain the failing `uuid` and `toml` example gates until their owners classify
   or resolve them. The `toml` stack overflow has no established cause.
4. Recheck the focused gates and record the final decision in T0236. Archive
   the historical patches and handoff only after the agreed acceptance gates
   pass or their scope is formally revised.

Earlier entries below retain their original verification scope.

## Revalidation baseline

Repository: telos-lang/telos  
Branch: feat/const-data  
Revalidated source HEAD: c4a9498eea37fbfab478afa6788c94e05dc7827f

The branch advanced after the first CLI planning commit due unrelated semantic-optimization planning. Revalidation confirmed the existing CLI plan and the relevant CLI/runtime source blobs were unchanged.

## Historical baseline matrix

| Area | State | Exact observation |
|---|---|---|
| packages/cli semantic core | substantial | typed schema/scanner/decoder/builder/help/completion/command catalog exist |
| library host independence | correct | Cli<T>.parse accepts explicit List<String> |
| test source | present | files live directly under packages/cli/tests |
| test manifest | inconsistent | Archon.toml names tests/runtime/src, which is absent |
| decoder public API | inconsistent, preferred repair identified | decoder.telos defines overloaded decode and package root explicitly imports/exports `decode(...)`; builder/tests/docs still use numbered names |
| scanner semantic cost | unresolved on remote | remote scanner still contains one large scan body |
| manual CliArguments | implemented | Self.cli -> Cli<Self> |
| CLI derivation | absent | accepted derivation pipeline does not know CliArguments |
| @command publication | implemented | typed ATTR001 registration exists |
| command invocation | absent by design | RegistrationTargetIdentity has no invocation capability |
| VM embedder context | precedent exists | host_variables and event sink are per-VM |
| VM argv context | absent | no dedicated program argv field/context |
| Universe System owner | verified | packages/universe/src/system.telos |
| System.args / argsBytes | absent | source/native surfaces do not expose them |
| native installation | verified | descriptor registry/installer in telos-core/src/native |
| telos run parser | partial | RunArgs has trailing program_args |
| telos run exactness | insufficient | program_args is Vec<String>, losing non-UTF-8 host argv |
| telos run transport | blocked | run_package rejects non-empty program_args |
| Archon run parser | absent | Command::Run(Common); Common has no program argv |
| Archon VM run seam | available | run_program* creates VM and sets host context before install_into |
| process exit | not integrated | no guest-controlled normal exit outcome propagated to hosts |
| persisted CLI schema | absent | artifact has no dedicated CLI schema section |
| shell scripts/LSP/docs | absent | only shell-independent CompletionItem exists |

## Original blockers

### B0 — package truth

The checked-in package manifest and public decoder surface disagree with source. C0 must fix both and execute the runtime target.

### B1 — exact argv is already lost in telos-cli

RunArgs.program_args is Vec<String>. That can support only the lossy System.args projection. It cannot support exact System.argsBytes for arbitrary Unix argv.

C3 should preserve Vec<OsString>, or an information-equivalent wrapper, after the host delimiter.

### B2 — guest argv capability does not exist

The core library can parse argv but ordinary Telos programs cannot obtain process argv. This is the principal end-to-end blocker.

### B3 — Archon lacks a program-argument namespace

Command::Run reuses Common, which is also used for build/check. C4 should introduce a run-specific wrapper and keep argv out of Common.

### B4 — guest exit needs a typed runtime outcome

System.exit must not call std::process::exit inside a VM primitive. Telos VMs run embedded inside Archon, tests, and tooling. Guest exit must terminate the guest execution and be mapped by the host to process status.

### B5 — runtime exit control plane is not settled

The current VM already separates ordinary guest failure, host resource termination, and fatal faults through `VmDriveError::{Guest, Resource, Fatal}`. Guest-language control transfers are separately represented by `Transfer::{Returned, Raise, NonLocalReturn, OperatorDecline}`.

A valid `System.exit(n)` is neither a catchable guest error nor a resource/fatal failure. C6 therefore requires an explicit non-catchable execution-termination design and an amendment/clarification to the still-proposed process decision before implementation.

### B6 — derivation authority is not settled

telos-ast/src/derivation.rs currently recognizes Init, Enum, Eq, and Hash. ATTR001 explicitly does not grant attributes authority to synthesize nominal conformances. C7 therefore begins with a language/compiler authority decision.

## Non-blocking later work

Derivation, registered command invocation, persisted schemas, completion scripts, LSP/Phaldoc, aliases, global options, environment fallbacks, and response/config expansion must not block C0-C6.

## Next implementation boundary

**C0–C5 implemented and verified on `consolidation-candidate` (HEAD `849ef0e79`, uncommitted).**

Executed verification results:
- **C0 (`packages/cli`):** `archon check` PASS (`checked cli 0.1.0: no errors`); `archon test` **27 passed, 1 failed, 0 skipped** per target (0 crashes). Fixed `Archon.toml` stale test path, selector imports, labeled `OptionSpec`/`PositionalSpec` constructors, `const data` on `@command` types, and two non-local `return` `DeadFrameError` bugs (`value.telos`, `value_test.telos`). Remaining 1 failure: `cli.subcommand::child parsers map into one sum type` hits pre-existing VM invariant `compiler-projected and receiver-derived runtime bindings conflict` (`telos-core/src/vm/send.rs`).
- **C1 (`ProgramLaunchContext`):** `cargo test -p telos-core --lib launch_context::tests` → **3 passed, 0 failed**.
- **C2 (`System.args` / `System.argsBytes`):** Added using `from universe.collection.bytes import Bytes` (singular path); `telos-native-surface-gen` regenerated 582 records (`GEN_EXIT=0`); `cargo build --bin telos --bin archon` (`BUILD_EXIT=0`); `telos universe ensure` (`UNIV_EXIT=0`). Windows/non-Unix `argsBytes` returns `RuntimeError::NotAllowed` until ABI is ratified.
- **C3 (`telos run`):** `RunArgs.program_args: Vec<OsString>`, non-empty rejection removed, `ProgramLaunchContext` installed before `install_into`. Verified `--help` and E2E `telos run ... -- --port 8080 --help` (`TELOS_RUN_EXIT=0`).
- **C4 (`archon run`):** `Command::Run(RunArgs)` + `ExecutionIntent<'a>`, threaded `ProgramLaunchContext` through `run_program*`. Verified `--help` and E2E `archon run -- --port 8080 --help` (`ARCHON_RUN_EXIT=0`).
- **C5 (E2E + Unix non-UTF-8):** Temporary `/tmp/cli_e2e_app` passed `archon run`, `telos run`, and raw Unix argv `[b"ok", b"bad\x80\xfe\xff", b""]` (`RC=0`, `System.args` lossy `bad`, `System.argsBytes` exact `LEN=6`, empty arg preserved `LEN=0`).
- **C6 (Process Exit Control Plane):** Ratified & implemented!
  - Immediate non-catchable termination (no `Block.on` catch, no `Block.ensure` unwind); `VmLifecycle::Exited(VmExitStatus)` + `VmExecutionOutcome<T> { Completed(T), Exit(VmExitStatus) }` (`VmDriveError` unchanged, strictly non-error per Contract R / D24).
  - `System.exit(_ code: Int) -> Never` added (`telos-native-surface-gen` → 583 records, `GEN_EXIT=0`; `cargo build --bin telos --bin archon`, `BUILD_EXIT=0`; `telos universe ensure`, `UNIV_EXIT=0`).
  - Shutdown owners (`Reactor::shutdown`, leak reporting, `ResourceTable::drain`, `RuntimeIo` flush) execute exactly once; exited VM rejects re-entry.
  - `cargo test -p telos-core --lib fatal::tests` → **3 passed, 0 failed**.
  - E2E verified across both `archon run` and `telos run`: `normal` (0), `exit0` (0), `exit2` (2, no `ArchonError::Run`), `exit42` (42), `on` (7, not caught), `ensure` (9, skipped), `invalid` (`-1`/`256` raise `RuntimeError::Type` without exiting VM).
- **C6 (`packages/cli` Ergonomics):** Added `Cli<T>.parseSystemArgs`, `Cli<T>.parseOrExit` (Help/Version → stdout + `System.exit(0)`, `CliError` → stderr + `System.exit(2)`), and `Cli<T>.run(_ action: (T) -> Unit)` in `packages/cli/src/cli.telos`. Verified `archon check` PASS (`checked cli 0.1.0: no errors`) and `archon test` (27 passed, 1 pre-existing `send.rs` failure, 0 regressions).
- **C7 (`CliArguments` Derivation — Authority, AST Gating & Conformance Elaboration):**
  - Added `Derivation::CliArguments` in `telos-ast/src/derivation.rs` (data-only; rejects `class` and associated data with `attr.deriving.inapplicable`, preserves `UnknownDerivation` for unknown names) and canonical trait-identity check `telos_semantic::cli_schema::is_canonical_cli_arguments_derivation` (rejects local shadowing `trait CliArguments`). Verified `cargo test -p telos-ast --test integration unknown_and_inapplicable_derivations_are_rejected` (1 passed) and `cargo test -p telos-semantic --lib cli_schema::tests` (2 passed).
  - Implemented compiler-owned `impl CliArguments for T` elaboration in `telos-modules/src/cli_derive.rs` (wired into `ParsedModuleUnit::new`, `telos-modules/src/resolver.rs`, and `telos-core/src/interpret.rs` / `materialize.rs` for bytecode lowering parity). Emits ordinary, fully typechecked `Self.cli -> Cli<Self>` using public `packages/cli` APIs (`CliBuilder`, `Decoder`, `flag`, `countFlag`, `requiredOption`, `optionalOption`, `defaultOption`, `repeatedOption`, `argument`, `optionalArgument`, `rest`, `cliValue<T>()`) with tail-clean nested `match` (arbitrary arity including `N > 8`, zero non-local `return` / zero `DeadFrameError`). Verified `cargo test -p telos-modules --lib cli_derive::tests` (1 passed).
  - E2E verified on temporary binary package with `ServeArgs` (`@short`, typed `@defaultValue(8080)`, `@flag`, `@countFlag`, `@argument`, `@rest`, `@help`) and `TenArgs` (arity 10 > 8):
    - `archon build` → `ARCHON_BUILD_RC=0`
    - `archon run -- -p 9090 -v --debug-level --debug-level app.toml one two` → `RUN_VALID_RC=0`, `SERVE_PORT=9090 VERBOSE=true DEBUG=2 CONFIG=app.toml EXTRAS=["one", "two"]`, `TEN_RES=Ok(Value(TenArgs(a1: 1, ..., a10: 99)))`
    - `archon run -- --help` → `RUN_HELP_RC=0` (full generated usage, options, arguments)
    - `archon run -- --bogus` → `RUN_BOGUS_RC=2` (`error: unknown option: --bogus`)
    - `telos inspect <artifact> cli` → `INSPECT_RC=0` (renders both `main::ServeArgs` and `main::TenArgs`)
  - Scope note: Sum/enum runtime conformance elaboration (`deriving CliArguments` on sum `data`) is currently gated on the compiler semantic rule `enum.case.static_behavior_unsupported` ("class-side trait requirements are not supported on enum targets"); `CLI_SCHEMA` static projection in C8 already supports both product and sum targets.
- **C8 (`CLI_SCHEMA` Artifact Section + Compiler Emission + `telos inspect`):** Implemented `SectionKind::CliSchema` (`TAG_CLI_SCHEMA = 12`), `TeloscCapabilities::CLI_SCHEMA = 1 << 8`, symmetric container validation (`telos-compiler-artifact/src/container.rs`), bounded deterministic `CliSchemaSectionV1` codec (`telos-compiler-artifact/src/cli_schema.rs`, 79 passed), semantic projection for both product and sum `deriving CliArguments` declarations (`telos-semantic/src/cli_schema.rs`), emission into `PackageProjection.cli_schema_bytes` (`telos-core/src/modules/package_artifact.rs`), and source-free `telos inspect <artifact> cli` (human + `--format json` in `telos-cli/src/inspect/cli.rs`).
  - Verified on non-CLI artifact (`artifacts/universe.telosc`): `present: false`, `no statically published CLI schema` (`INSPECT_HUMAN_EXIT=0`, `INSPECT_JSON_EXIT=0`).
  - Verified E2E on temporary package with both product (`ServeArgs`) and sum (`ToolCmd`) `deriving CliArguments`: `archon build` emitted `CLI_SCHEMA` (`E2E_BUILD_EXIT=0`); `telos inspect <artifact> cli` rendered full options, positionals, rest args, and subcommand tree in both human and JSON (`E2E_INSPECT_HUMAN_EXIT=0`, `E2E_INSPECT_JSON_EXIT=0`).

At that checkpoint the remaining work included **C7 sum-type runtime elaboration** (blocked on lifting `enum.case.static_behavior_unsupported` for class-side trait requirements on enum/sum targets) + `@flatten` diagnostic, **C0/C8 VM bug** (`telos-core/src/vm/send.rs:{1542,1566,1632}` binding conflict on sum-mapped subcommand parsers), and **C9–C11** (checked `@command` invocation, package features, tooling).


## Additional verified implementation facts

- `telos-cli::execute` already accepts `IntoIterator<Item = OsString>`; exact guest argv is lost only when `RunArgs.program_args` narrows the post-`--` tail to `Vec<String>`.
- `packages/universe/src/system.telos` can import `Bytes` from `universe.collections.bytes`.
- Native list construction already uses `VM::alloc_string_value` / `Heap::alloc_list`; exact byte values use `Heap::alloc_bytes(BytesObject::from_vec(...))`.
- `LoadedPackageArtifact::install_into` returns `VmDriveResult<()>`, so C6 must account for that boundary explicitly.
- Runtime shutdown hooks already exist as `Reactor::shutdown` and `ResourceTable::drain`; C6 should compose those owners rather than invent parallel shutdown machinery.
- Artifact section tags currently end at `TEST_ENTRIES = 11`. If C8's dedicated section is approved, the planned next tag is `CLI_SCHEMA = 12`; the recommended header capability is the next free bit, `1 << 8`, with symmetric capability/section validation.

## T0236 consultation on generated imports

The M4 package test failed during publication. Both module and callable phase
evidence referenced a synthetic source import that had no site in the module
world. The architectural review confirmed that the resolver already accepts
linked module aliases without a source binding. Keep the alias in the linked
read table and publish its compiler-generated requirement. Reserve symbolic
import identities for source imports. The artifact validators stay unchanged.

## Integration on 849ef0e79

Worktree: `/Users/altunhasanli/telos-lang/.worktrees/consolidation-candidate` (`candidate/foundational-consolidation-20261216`).
State: **IN PROGRESS** — not release-complete.

### Milestone matrix

| Milestone | Implementation state | Verification state |
|---|---|---|
| M1–M3 | Retained inherited implementation | Previously focused-tested |
| M4 — canonical CLI derivation | Implemented, with generated import and derived parser runtime fixes | FOCUSED_TESTED (`cli_derive_plan`, 35 differential passed) |
| M5 — process/runtime integration | Retained inherited implementation | Previously focused-tested, exercised by demos |
| M6 — `CLI_SCHEMA` V2 | Codec, V1 upgrade, projection, emission, inspection, capability preservation implemented | FOCUSED_TESTED (`telos-compiler-artifact --lib`: 82 passed, 1 ignored) |
| M7 — checked registered commands | Semantic hook conformance evidence propagation fixed (`StaticRootCall.evidence` + `Op::Publish` merge); artifact authority, native bridge, typed dispatcher, and examples present | Positive path verified with strict closed-evidence & witness-materialization checks intact (`Hello, Telos`, `dispatcher_test`: 39 passed, `registered-commands` check clean); full C9 negative/authority hardening ongoing |
| M8 — static tooling and LSP | Shared VM-free tooling (`telos-cli-tooling`), V2 consumers, LSP hover/completion integration, source-free verification script | FOCUSED_TESTED (`telos-cli-tooling --lib`: 4 passed); extended M8 coverage ongoing |
| M9 — applications and demos | Manual, derived, and registered-commands examples; semver and uuid launchers | Partial E2E verified; `packages/uuid` representation test has 2 pre-existing underconstrained `None` errors; `packages/toml` inherited baseline |
| M10 — specs and release verification | Normative/package/workflow docs updated | INCOMPLETE (normative process/env spec promotion, traceability, Q1–Q16, Sloptrim, Graphify, full workspace hygiene pending) |

### M7 evidence propagation fix (completed on this run)

- Root cause: `StaticRootCall` dropped the originating hook `impl`'s discharged `where`-clause conformance proofs, `enter_root_call` initialized `CallableFrame.evidence` to an empty map, and `staged_context_call_evidence` for `AttributeContextOperation::Publish` only retained `publish<K, M>`'s own specialization rather than merging the enclosing hook's certified specialization and conformance proofs.
- Fix:
  - `telos-semantic/src/session.rs`: prove `GenericConstraint::Conforms` obligations from the selected `ConformanceContribution.generic_signature` under `selected.evidence.impl_environment.bindings` (with `derived_conformance_rules`) and attach them to `StaticRootCall.evidence`.
  - `telos-semantic/src/static_eval/machine.rs`: retain `root_call_environment` and `root_call_evidence` on `StaticEvaluator`, populate `CallableFrame.evidence` in `enter_root_call`, and merge (deduplicated, fail-closed on conflict) into `StagedCallEvidence` for `AttributeContextOperation::Publish`.
  - `telos-semantic/src/artifact/export.rs`: populate `evidence: vec![]` in the test `StaticRootCall` fixture.
  - `packages/cli/src/dispatcher.telos`: removed temporary `eprint(err.message)` diagnostic.
- Verified with strict runtime closed-evidence and witness-materialization validation unchanged:
  - `cargo build -p archon -p telos-cli --bins` → exit 0 (`/tmp/cli-build7.log`)
  - `archon run --toolchain . --manifest-path packages/cli/examples/registered-commands/Archon.toml --offline -- greet --name Telos` → `Hello, Telos` (exit 0)
  - `archon test --toolchain . --manifest-path packages/cli/Archon.toml --test dispatcher_test --offline` → `39 passed, 0 failed, 0 skipped` (exit 0)
  - `archon check --toolchain . --manifest-path packages/cli/examples/registered-commands/Archon.toml --offline` → `checked registered-commands 0.1.0: no errors`
  - `git diff --check` → exit 0
  - `cargo test -p telos-compiler-artifact --lib` → `82 passed; 0 failed; 1 ignored`
  - `cargo test -p telos-cli-tooling --lib` → `4 passed; 0 failed`

### Verified receipts (`/tmp/cli-verify-batch.log`, `/tmp/cli-m9-batch.log`)

- `cargo build -p archon -p telos-cli --bins` → exit `0` (`/tmp/cli-build7.log`)
- `git diff --check` → exit `0`
- `archon test --toolchain . --manifest-path packages/cli/Archon.toml --offline` → `624 passed, 0 failed, 0 skipped` (exit `0`; Archon aggregate count across discovered targets)
- `archon test --toolchain . --manifest-path packages/cli/Archon.toml --test dispatcher_test --offline` → `39 passed, 0 failed, 0 skipped` (exit `0`)
- `archon check` and `archon build` → exit `0` for all 6 manifests (`cli`, `semver`, `uuid`, `manual-cli`, `derived-cli`, `registered-commands`)
- `archon test --toolchain . --manifest-path packages/semver/Archon.toml --offline` → `28 passed` (exit `0`)
- `archon test --toolchain . --manifest-path packages/uuid/Archon.toml --offline` → failed in unchanged fixture `packages/uuid/tests/representation.telos` (`associated.generic.underconstrained` on bare `None`; masked by `tail` exit status in batch log)
- Launchers (all exit `0`): `manual-cli --help`, `derived-cli --help`, `derived-cli greet --name Telos --shout` (`HELLO, TELOS`), `derived-cli status` (`status: ok`), `registered-commands greet --name Telos` (`Hello, Telos`), `semver parse 1.2.3` (`1.2.3`), `uuid --count 1` (emitted valid UUID)
- `sh docs/workflow/plans/tooling/cli/verification/source-free.sh` → exit `0`
- Source-free registered invocation (`telos run --universe artifacts/universe.telosc --with-artifact cli.telosc reg.telosc -- greet --name Telos`, temp source deleted) → `Hello, Telos` (exit `0`; `CLI_SCHEMA` v2 and `REGISTRATION_ENTRIES_V1` v1 present and validated)
- `graphify update .` → rebuilt `177229 nodes, 311759 edges, 12831 communities` (`/tmp/cli-graphify.log`)
- `cargo test -p telos-compiler-artifact --lib` → `82 passed; 0 failed; 1 ignored`
- `cargo test -p telos-cli-tooling --lib` → `4 passed; 0 failed`
- `cargo test -p telos-lsp --test integration cli_attribute_completion_filters_incomplete_prefix` → `1 passed; 0 failed; 69 filtered out`
- `cargo test -p telos-semantic --lib cli_derive_plan` → `3 passed; 0 failed`
- `cargo test -p telos-semantic --lib cli_schema` → `0 tests`
- `cargo test -p telos-semantic --lib artifact_manifest_covers_every_snapshot_field` → `1 passed; 0 failed`

### Next actions

1. Complete remaining extended M8 tooling/LSP coverage (identity-first diff matching, nested completions, CLI diff E2E, hover/navigation/invalidation LSP tests) and promote the normative process/environment spec under `docs/spec/`.
2. Resolve remaining inherited baselines outside this slice (`packages/uuid` `Set::add`, `packages/toml` `packages/parse` generic inference) and run full workspace `clippy` / selective `rustfmt`.

### C9/M7 hardening & M8/M10 updates (this session)

- `telos-core/src/vm/dispatch.rs`: exposed `materialize_single_conformance_slot_against` as `pub(crate)`.
- `telos-core/src/primitive/module.rs`: isolated `bind_registered_unary` from the launcher's type environment (`RuntimeTypeEnvironmentId::EMPTY`), rejected `RuntimeTypeRecipe::Template(_)` in `DerivedConditional.type_bindings` and `trait_args`, emitted distinct stale-target errors, extracted `validate_registration_slot_recipe` and `authority_matches_registration`, and added unit tests (`2 passed; 0 failed`).
- `telos-semantic/src/static_eval/machine.rs`: extracted `merge_publish_root_evidence` and added unit test verifying `Publish` inherits root hook specialization/conformance proofs, deduplicates identical entries, and fails closed with `AttributeContextMisuse` on conflicts (`1 passed; 0 failed`).
- `packages/cli/src/catalog.telos` & `packages/cli/src/dispatcher.telos`: added `CommandCatalog.discoverDescriptors` (preserving `CommandCatalog.discover` validation), allowed `CommandDispatcher` to classify `DuplicateRegistration` without throwing at construction and `StaleTargetIdentity` on stale-authority errors; added `packages/cli/tests/duplicate_registration_fixture.telos` and duplicate-registration case in `packages/cli/tests/dispatcher_test.telos`.
- `telos-cli-tooling/src/doc.rs`: added unit tests for Markdown/man escaping, aliases, deprecations, global flags, choices, and hidden-item suppression (`telos-cli-tooling --lib`: `6 passed; 0 failed`).
- `docs/workflow/plans/tooling/cli/verification/source-free.sh`: expanded to verify source-free registered command invocation (`--universe ... --with-artifact cli.telosc`) and cross-artifact JSON diff (`SOURCE_FREE_EXIT=0`).
- `docs/workflow/plans/tooling/cli/QUESTIONS.md` & `packages/cli/docs/command-registration.md`: documented C9 explicit `dispatch<A>` decision (deferring heterogeneous automatic dispatch) and Q1–Q16 resolution summary. Both passed Sloptrim (`clean`, scores `13` and `11`).
- Verification: `cargo build -p archon -p telos-cli` exit `0`; `archon test --toolchain . --manifest-path packages/cli/Archon.toml --offline` → `680 passed, 0 failed`; `git diff --check` exit `0`.
- Extended M8/M10 receipts:
  - `telos-cli-tooling/src/diff.rs`: command rename with retained alias (`Compatible`), positional choice narrowing (`Breaking`) vs. widening (`NeedsReview`), and tests.
  - `telos-cli-tooling/src/completions.rs`: escaping corpus and nested Fish subcommand options tests (`telos-cli-tooling --lib`: `10 passed, 0 failed`).
  - `telos-lsp/tests/jsonrpc_completion.rs`: `unrelated_attribute_prefix_does_not_receive_cli_completions` (`1 passed`) and `cli_attribute_completion_updates_after_did_change` (`2 passed` under `cli_attribute_completion`).
  - `docs/spec/universe/process.md`: promoted normative process and environment specification (linked from `docs/spec/README.md` and `docs/spec/toolchain/telos-cli.md`; Sloptrim `clean`, score `13`).
  - `cargo clippy --workspace --all-targets -- -D warnings` (`/tmp/cli-clippy.log`): exit `101` — 3 lint errors reached (`telos-ast` `items after a test module`, 2× `telos-compiler-artifact/src/cli_schema.rs` `field_reassign_with_default`).
  - `graphify update .` (`/tmp/cli-graphify2.log`): exit `0` (`177259 nodes, 311845 edges, 12693 communities`).
