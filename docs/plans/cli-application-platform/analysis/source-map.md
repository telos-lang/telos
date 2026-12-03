# Source map

This map names implementation owners revalidated at 3f210ffd76401c35e1b8e3635461a210cabba6e1.

## packages/cli

| File | Important responsibility | Planned work |
|---|---|---|
| packages/cli/Archon.toml | package/test worlds | C0 reconcile tests path |
| packages/cli/src/.telos | public exports | C0 make decoder export shape truthful |
| packages/cli/src/schema.telos | CliSchema, option/positional/command specs, validation/indexes | C10 aliases/global/value-source metadata |
| packages/cli/src/scanner.telos | scan and token assignment | C0 budget-safe decomposition if required |
| packages/cli/src/raw_matches.telos | raw occurrence storage | preserve snapshot/ownership invariants |
| packages/cli/src/value.telos | CliValue, ValueParser<T> | C7 derived parser lookup/reuse |
| packages/cli/src/decoder.telos | Decoder<T>, decode family | C0 normalize public arity API |
| packages/cli/src/binding.telos | typed option/argument bindings | C7 generation target; C10 value-source extensions |
| packages/cli/src/builder.telos | CliBuilder, CliGroupBuilder | C0 decoder normalization; C10 command-tree features |
| packages/cli/src/cli.telos | CliOutcome<T>, Cli<T>, group dispatch | C10 child indexing/global option semantics |
| packages/cli/src/help.telos | deterministic help | C10 richer schema projection |
| packages/cli/src/completion.telos | shell-independent completion metadata | C10 metadata expansion; C11 consumers |
| packages/cli/src/error.telos | structured CliError | C10 richer structured diagnostics if adopted |
| packages/cli/src/arguments.telos | CliArguments | semantic reference for C7 |
| packages/cli/src/attributes.telos | passive @flag/@option/etc. | C7 compiler input only |
| packages/cli/src/command.telos | @command RegistrationDerive | C9 preserve typed publication contract |
| packages/cli/src/catalog.telos | CommandDescriptor/CommandCatalog | C9 consume general callable authority |

## Runtime and Universe

| File | Planned work |
|---|---|
| packages/universe/src/system.telos | C2 args/argsBytes; C6 exit after accepted semantics |
| telos-core/src/vm/mod.rs | C1 launch context field/accessors/setter |
| telos-core/src/vm/bootstrap.rs | C1 initialize empty launch context |
| telos-core/src/primitive/system.rs | C2 argv projections; C6 controlled exit |
| telos-core/src/native/registry.rs | descriptor/census verification point |
| telos-core/src/native/install.rs | deterministic descriptor installation verification |
| telos-core/src/native/source.rs | canonical System source identity verification |

Important correction: do not target an obsolete telos-core/src/universe/primitives.rs manual-install path.

## Rust telos driver

| File | Symbol | Planned work |
|---|---|---|
| telos-cli/src/cli.rs | RunArgs.program_args | C3 preserve OsString/native representation |
| telos-cli/src/input.rs | run_package | C3 remove rejection and set launch context before install_into |
| telos-cli/src/lib.rs | top-level dispatch/status mapping | C6 preserve requested guest exit status |

## Archon

| File | Symbol | Planned work |
|---|---|---|
| archon/src/cli.rs | Command::Run(Common) | C4 introduce run-specific RunArgs |
| archon/src/cli.rs | Common | keep guest argv out of shared check/build options |
| archon/src/cli.rs | dispatch / act | thread run argv through standalone/workspace branches |
| archon/src/cli.rs | run_program* | install canonical launch context once |
| Archon CLI/integration tests | parser/subprocess behavior | C4-C6 exact delimiter/status coverage |

## Derivation

Before C7 inspect and coordinate:

- docs/spec/lang/traits/derivation.md;
- docs/spec/next/attributes/deriving.md;
- telos-ast/src/derivation.rs;
- semantic derived-conformance/coherence infrastructure;
- compiler lowering/code generation;
- packages/cli/docs/attributes-and-derivation.md.

## ATTR001 command execution

Before C9 trace:

- packages/universe/src/attribute.telos;
- telos-semantic/src/attribute_publication.rs and staging/export paths;
- telos-compiler-artifact/src/attribute.rs;
- runtime attribute materialization;
- callable identity-to-runtime-authority APIs.

C9 must reuse the general bridge these systems establish.

## Artifact schema

Recommended C8 owners:

- telos-compiler-artifact/src/section.rs;
- new telos-compiler-artifact/src/cli_schema.rs;
- container/payload reader integration;
- compiler artifact capture/export;
- telos inspect readers.
