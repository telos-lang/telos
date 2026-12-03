# Source map

This map names the current implementation owners that future patches should inspect before editing.

## packages/cli

| File | Important symbols / responsibility | Planned work |
|---|---|---|
| packages/cli/Archon.toml | package/test world declaration | C0 reconcile tests path |
| packages/cli/src/.telos | root exports | keep public API truthful after decoder/feature changes |
| packages/cli/src/schema.telos | CliSchema, OptionSpec, PositionalSpec, CommandSpec | future aliases/global options/persisted schema alignment |
| packages/cli/src/scanner.telos | scan, addOption, longParts, shortAttachedValue | budget-safe decomposition; preserve semantics |
| packages/cli/src/raw_matches.telos | RawMatches | keep snapshot/ownership invariants |
| packages/cli/src/value.telos | CliValue, ValueParser<T> | value parser ergonomics and derived-type reuse |
| packages/cli/src/decoder.telos | Decoder<T>, constantDecoder, decode overload family | C0 settle fixed-arity public API |
| packages/cli/src/binding.telos | OptionBinding, ArgumentBinding and constructors | future value-source metadata only if schema owns it |
| packages/cli/src/builder.telos | CliBuilder, CliGroupBuilder | decoder API reconciliation; global/group features |
| packages/cli/src/cli.telos | CliOutcome<T>, Cli<T>, group/versionedGroup | command indexing/global parsing if adopted |
| packages/cli/src/help.telos | renderHelp | richer deterministic help projection |
| packages/cli/src/completion.telos | CompletionItem, completionItems | shell-independent model evolution |
| packages/cli/src/arguments.telos | CliArguments | manual semantic baseline for derivation |
| packages/cli/src/attributes.telos | passive CLI field metadata | compiler derivation input; no runtime magic |
| packages/cli/src/command.telos | @command, RegistrationDerive | retain typed registration contract |
| packages/cli/src/catalog.telos | CommandDescriptor, CommandCatalog | consume checked callable bridge later |
| packages/cli/src/error.telos | CliError | diagnostics categories, suggestions if added |
| packages/cli/tests/* | package-owned runtime suites | move/repoint manifest; expand acceptance semantics |

## Telos Rust driver

| File | Symbol | Planned work |
|---|---|---|
| telos-cli/src/cli.rs | RunArgs.program_args | preserve exact host argv representation as far as clap/platform permits |
| telos-cli/src/input.rs | run_package | remove explicit rejection only after VM launch-context API exists |
| telos-cli/src/lib.rs | dispatch/run | preserve tool-vs-program argument boundary and exit classes |

## Archon

| File | Symbol / area | Planned work |
|---|---|---|
| archon/src/cli.rs | Command::Run, Common/ProjectCommon, act | introduce run-specific trailing program args; thread through standalone/workspace execution |
| archon/src/cli.rs | run_program, run_program_with_events, run_program_supervised | accept launch context/argv and install it on VM |
| archon/src/target.rs | run target selection | no argv semantics; keep target selection separate |
| archon tests | CLI/driver integration | exact -- boundary and guest observation tests |

If run execution is later refactored out of archon/src/cli.rs, preserve one canonical host-to-VM argv path.

## VM/runtime

| File | Symbol / area | Planned work |
|---|---|---|
| telos-core/src/vm/mod.rs | VM host-owned context, set_host_variables | add launch-context/argv ownership API |
| telos-core/src/primitive/system.rs | System native primitives | implement args/argsBytes/exit only under accepted runtime authority |
| telos-core/src/universe/primitives.rs | native installation/census | register new System primitives and update floor evidence as required |
| packages/universe source owning System | native declarations/wrappers | expose typed source surface matching native contract |

## Specifications and decisions

| Document | Relevance |
|---|---|
| docs/decisions/proposed/process-and-environment-surface.md | proposed argv/env/exit semantic contract |
| docs/implementation-spec/executable-products/06-spec-cli-contract.md | already states that arguments after -- belong to the program |
| docs/plans/README.md | planning workspace authority boundary |

Before implementation, search for moved/renamed toolchain specs and any newer accepted decision superseding the proposed process record.

## Compiler/ATTR001 integration to locate during W6/W7

The exact compiler files can move as attribute/derivation work evolves. Before patching, trace:

- RegistrationDerive handling and PublishedRegistration production;
- RegistrationTargetIdentity construction and validation;
- derive/conformance synthesis infrastructure;
- artifact metadata/publication for compiler-generated descriptive products;
- callable identity resolution and invocation authority.

Do not hard-code a CLI-specific bypass around those systems.
