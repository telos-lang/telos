# Status

## Revalidation baseline

Repository: telos-lang/telos  
Branch: feat/const-data  
Revalidated remote HEAD: 3f210ffd76401c35e1b8e3635461a210cabba6e1

The branch advanced after the first CLI planning commit due unrelated semantic-optimization planning. Revalidation confirmed the existing CLI plan and the relevant CLI/runtime source blobs were unchanged.

## Current state matrix

| Area | State | Exact observation |
|---|---|---|
| packages/cli semantic core | substantial | typed schema/scanner/decoder/builder/help/completion/command catalog exist |
| library host independence | correct | Cli<T>.parse accepts explicit List<String> |
| test source | present | files live directly under packages/cli/tests |
| test manifest | inconsistent | Archon.toml names tests/runtime/src, which is absent |
| decoder public API | inconsistent | decoder.telos exports overloaded decode; builder imports decode2...decode8 |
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

## Immediate blockers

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

### B5 — derivation authority is not settled

telos-ast/src/derivation.rs currently recognizes Init, Enum, Eq, and Hash. ATTR001 explicitly does not grant attributes authority to synthesize nominal conformances. C7 therefore begins with a language/compiler authority decision.

## Non-blocking later work

Derivation, registered command invocation, persisted schemas, completion scripts, LSP/Phaldoc, aliases, global options, environment fallbacks, and response/config expansion must not block C0-C6.

## Next implementation boundary

**C0 only.**

Do not begin runtime argv integration while the remote package still has a manifest/API inconsistency. Once C0 passes, C1-C5 can proceed independently of derivation and command registration.
