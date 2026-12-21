# Revalidation audit — 2026-12-03

## Scope

This audit re-read the live feat/const-data branch before expanding the CLI plan.

Initial revalidated HEAD: 3f210ffd76401c35e1b8e3635461a210cabba6e1

The intervening branch changes were unrelated semantic-optimization planning. Relevant CLI/runtime source blobs and the first CLI plan remained unchanged.

## Package-local facts

### Test world mismatch remains

packages/cli/Archon.toml declares tests/runtime/src, while checked-in tests remain directly under packages/cli/tests and that nested directory does not exist.

The authoritative package-model specification confirms that [tests].path defaults to "tests". Therefore the preferred C0 repair is to remove the stale path override (or explicitly set path = "tests"); moving the existing test tree is unnecessary.

C0 must make that repair before claiming executable package tests.

### Decoder naming mismatch remains

decoder.telos declares overloaded export functions named decode for arities two through eight.

builder.telos imports and calls decode2 through decode8. Existing package documentation also refers to numbered helpers in places.

Compile evidence must settle one public API, then decoder, builder, tests, docs, and root exports must agree.

### Scanner remains monolithic on the remote branch

Remote scanner.telos still combines special requests, long option parsing, short clusters, positionals/rest, and final validation in one scan function.

If local work has already split it to resolve semantic budget exhaustion, that work is not represented by this remote branch and must be reconciled before C0 evidence is recorded.

Recommended decomposition when compiler evidence requires it:

~~~text
scan
  -> scanLongOption
  -> scanShortOptions
  -> scanPositional
  -> addOption
~~~

Keep one explicit outer argv loop and make cursor movement visible in helper return values.

## Runtime facts

### Current System owner

System is now source-owned by:

~~~text
packages/universe/src/system.telos
~~~

C2 and C6 must target this file, not the older concurrency/fiber location.

### Native installation is descriptor-driven

Current architecture:

~~~text
primitive implementation
  + telos_native_macros::primitive descriptor
          |
          v
distributed PRIMITIVES registry
          |
          v
telos-core/src/native/registry.rs
          |
          v
telos-core/src/native/install.rs
~~~

New System primitives must use this architecture.

### VM embedder context already exists

VM contains host_variables and host_event_sink with public setters. vm/bootstrap.rs initializes host_variables in new_kernel_with_output.

This is the correct precedent for per-VM launch context, but argv should remain a dedicated typed field/context rather than a serialized host variable.

## telos driver facts

telos-cli/src/cli.rs::RunArgs currently declares:

~~~rust
#[arg(last = true)]
pub program_args: Vec<String>,
~~~

This models the host delimiter but loses exact non-UTF-8 host argv.

telos-cli/src/input.rs::run_package still rejects any non-empty program_args before VM creation.

C3 must both preserve native representation and remove the rejection after C1 exists.

## Archon facts

Command::Run still contains Common. Common is shared by check/build/run and has no program argv.

The ordinary runtime path converges at:

~~~text
run_program
  -> run_program_with_events
    -> run_program_supervised
      -> toolchain.universe.new_vm()
      -> vm.set_output(...)
      -> vm.set_host_variables(...)
      -> vm.set_host_event_sink(...)
      -> vm.set_execution_control(...)
      -> loaded.install_into(&mut vm)
~~~

Both standalone and workspace BuildAction::Run branches call run_program. This is the correct seam for C4 launch-context installation.

## Derivation facts

The accepted nominal derivation owner currently supports a closed set. telos-ast/src/derivation.rs classifies Init, Enum, Eq, and Hash and rejects unknown names.

ATTR001 separately specifies that attributes do not originate nominal conformance authority.

Therefore deriving CliArguments requires an explicit language/compiler ownership decision before implementation.

## Artifact facts

telos-compiler-artifact/src/section.rs currently has known tags through TEST_ENTRIES at tag 11. No CLI schema product exists.

If C8 adopts a dedicated CLI_SCHEMA section, it needs a new known tag, bounded versioned codec, deterministic ordering, and stable identities. It must not persist VM-local Symbol handles or executable closures.

## Corrected implementation paths

~~~text
System source:
  packages/universe/src/system.telos

native descriptor system:
  telos-core/src/native/registry.rs
  telos-core/src/native/install.rs
  telos-core/src/native/source.rs

VM state:
  telos-core/src/vm/mod.rs
  telos-core/src/vm/bootstrap.rs

telos run:
  telos-cli/src/cli.rs
  telos-cli/src/input.rs

Archon run:
  archon/src/cli.rs

derivation authority:
  docs/spec/lang/traits/derivation.md
  docs/spec/next/attributes/deriving.md
  telos-ast/src/derivation.rs

artifact schema:
  telos-compiler-artifact/src/section.rs
~~~


## Follow-up whole-plan revalidation

A second live-branch audit was performed at source baseline `c4a9498eea37fbfab478afa6788c94e05dc7827f`. Intervening commits were unrelated semantic-optimization documentation; the relevant CLI/runtime source contracts remained unchanged.

The follow-up additionally verified:

- package root explicitly exports overloaded `decode(...)`;
- `telos-cli::execute` already accepts `OsString`, isolating the lossy narrowing to `RunArgs.program_args`;
- `VmDriveError` is a failure-only host plane and `Transfer` is a separate guest control plane;
- `LoadedPackageArtifact::install_into` returns `VmDriveResult<()>`;
- reactor/resource shutdown owners already exist;
- `System.leakReport`/Bytes primitives provide concrete List/String/Bytes allocation precedents;
- artifact tags end at 11 and capability bits at `1 << 7`, making tag 12 / bit `1 << 8` the next available recommended slots for C8.
