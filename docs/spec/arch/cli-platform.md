# CLI application platform

This page describes the implemented boundary between the CLI package, compiler,
runtime and static tools. The [derivation language contract](../lang/traits/derivation.md#cli-argument-conformance) owns the language rules.
The [process contract](../universe/process.md) owns
guest arguments, environment and exit behavior. The [package API](../../../packages/cli/docs/api-reference.md)
owns the application-facing parser and builder.

## Parsing and process transport

`packages/cli` owns `CliSchema`, `RawMatches`, `Decoder<T>` and `Cli<T>`.
The scanner interprets an explicit argument list. Environment lookup is supplied
to the value-decoding path. The host drivers supply a per-VM
`ProgramLaunchContext` through `telos-core/src/vm/launch_context.rs`.
The VM returns a requested exit to the host after shutdown bookkeeping.

## Derivation and registration

The semantic `CliDerivationPlan` in `telos-semantic/src/cli_derive_plan.rs`
supplies both generated parser elaboration in
`telos-semantic/src/cli_derive.rs` and descriptive schema projection in
`telos-semantic/src/cli_schema.rs`. Canonical trait and attribute resolution
precedes elaboration. Artifact construction does not execute a manual
`CliArguments.cli` implementation.

`CommandCatalog` discovers descriptive registrations. The registered unary
binding in `telos-core/src/primitive/module.rs` checks the registration
authority, receiver, closed argument contract and conformance evidence before
binding the handler. Stable identity conversion uses the VM's project context.
The registration target identity alone grants no invocation capability.

## Artifact consumers

The [Telosc container](../compiler/telosc.md) carries the CLI schema and
registration entry sections under their respective capability bits.
`telos-cli-tooling` consumes the decoded schema for documentation, shell
completion, editor presentation and compatibility reports. Archon and Telos
share the tooling implementation. These operations do not initialize guest
code. The language server reads the semantic derivation snapshot for source hover
and uses the ordinary compiler source index for navigation. Project-backed
hover and edit verification remains blocked by semantic publication.

## Evidence and limits

The CLI package's `runtime` target covers the exported test modules once.
The source-free script in `docs/workflow/plans/tooling/cli/verification/`
checks artifact inspection, tooling and registered invocation. Focused Rust
tests cover schema tooling and registration validation. The
[T0236 record](../../workflow/tasks/open/tooling.cli-application-platform.md)
tracks qualification and any remaining release gates.
