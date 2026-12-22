# Status

> [T0236 — Complete CLI application platform integration](../../../tasks/open/tooling.cli-application-platform.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


## Revalidation baseline

Repository: telos-lang/telos  
Branch: feat/const-data  
Revalidated source HEAD: c4a9498eea37fbfab478afa6788c94e05dc7827f

The branch advanced after the first CLI planning commit due unrelated semantic-optimization planning. Revalidation confirmed the existing CLI plan and the relevant CLI/runtime source blobs were unchanged.

## Current state matrix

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

### B5 — runtime exit control plane is not settled

The current VM already separates ordinary guest failure, host resource termination, and fatal faults through `VmDriveError::{Guest, Resource, Fatal}`. Guest-language control transfers are separately represented by `Transfer::{Returned, Raise, NonLocalReturn, OperatorDecline}`.

A valid `System.exit(n)` is neither a catchable guest error nor a resource/fatal failure. C6 therefore requires an explicit non-catchable execution-termination design and an amendment/clarification to the still-proposed process decision before implementation.

### B6 — derivation authority is not settled

telos-ast/src/derivation.rs currently recognizes Init, Enum, Eq, and Hash. ATTR001 explicitly does not grant attributes authority to synthesize nominal conformances. C7 therefore begins with a language/compiler authority decision.

## Non-blocking later work

Derivation, registered command invocation, persisted schemas, completion scripts, LSP/Phaldoc, aliases, global options, environment fallbacks, and response/config expansion must not block C0-C6.

## Next implementation boundary

**C0 only.**

Do not begin runtime argv integration while the remote package still has a manifest/API inconsistency. Once C0 passes, C1-C5 can proceed independently of derivation and command registration.


## Additional verified implementation facts

- `telos-cli::execute` already accepts `IntoIterator<Item = OsString>`; exact guest argv is lost only when `RunArgs.program_args` narrows the post-`--` tail to `Vec<String>`.
- `packages/universe/src/system.telos` can import `Bytes` from `universe.collections.bytes`.
- Native list construction already uses `VM::alloc_string_value` / `Heap::alloc_list`; exact byte values use `Heap::alloc_bytes(BytesObject::from_vec(...))`.
- `LoadedPackageArtifact::install_into` returns `VmDriveResult<()>`, so C6 must account for that boundary explicitly.
- Runtime shutdown hooks already exist as `Reactor::shutdown` and `ResourceTable::drain`; C6 should compose those owners rather than invent parallel shutdown machinery.
- Artifact section tags currently end at `TEST_ENTRIES = 11`. If C8's dedicated section is approved, the planned next tag is `CLI_SCHEMA = 12`; the recommended header capability is the next free bit, `1 << 8`, with symmetric capability/section validation.
