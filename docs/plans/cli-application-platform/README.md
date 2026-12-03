# CLI application platform

Status: repository-grounded planning workspace for making packages/cli the standard command-line application library for Telos programs and completing the host/runtime/toolchain bridges required to use it from real executables.

Branch baseline: feat/const-data  
Remote baseline HEAD: 7633aed0b02751e8645f6ce86c323e309b3857ce  
Baseline source: GitHub branch snapshot; no local dirty-tree claims are made here.

## Mission

Turn the existing typed packages/cli library into an end-to-end CLI application platform without moving command-line parsing policy into Rust or the VM.

The target architecture is:

~~~text
shell / parent process
        |
        v
telos or archon host command parser
        |
        | program argv after --
        v
VM launch context
        |
        +--> System.args       -> List<String>
        +--> System.argsBytes  -> List<Bytes>
        |
        v
packages/cli
        |
        +--> CliSchema
        +--> scanner
        +--> RawMatches
        +--> Decoder<T>
        +--> Cli<T>
        |
        v
application value T
~~~

The plan also covers compiler-owned CliArguments derivation, registered command execution, help/completion generation, static CLI schema publication, diagnostics, exit semantics, and large-application ergonomics.

## Core ownership rule

The VM transports process facts. The cli package interprets command-line syntax.

Rust and native runtime layers must not learn about long options, short clusters, subcommands, constraints, CliSchema, Decoder, or help rendering. They provide only general process capabilities such as argv and exit. Conversely, packages/cli must not fabricate host capabilities such as process argv, environment access, or process termination.

## Current architectural strengths

The existing package already has the correct semantic center:

- typed Cli<T> results rather than string-keyed application match bags;
- frozen descriptive CliSchema;
- host-independent parsing from List<String>;
- typed ValueParser<T> and CliValue;
- typed option and positional bindings;
- requiredness, repeatability, defaults, rest arguments, and constraints;
- subcommand groups;
- schema-derived help and completion metadata;
- manual CliArguments;
- passive ATTR001 CLI metadata;
- typed @command registration and descriptive CommandCatalog.

The integration work should preserve this core rather than replace it with a Rust-owned parser.

## Workstreams

| Workstream | Responsibility |
|---|---|
| W0 package stabilization | make packages/cli internally consistent, buildable, testable, and budget-stable |
| W1 runtime launch context | add immutable exact program argv to VM launch state |
| W2 System process surface | expose System.args / argsBytes and process exit under the owning runtime decision |
| W3 telos run integration | transport telos-cli RunArgs.program_args into the VM |
| W4 Archon run integration | parse argv after -- and transport it through package execution |
| W5 executable CLI contract | define application-facing parse/help/error/exit behavior and acceptance fixtures |
| W6 compiler derivation | implement deriving CliArguments from compiler-owned metadata interpretation |
| W7 command execution | bridge validated registration identity to callable authority without weakening ATTR001 |
| W8 static tooling | publish descriptive CLI schemas for inspect, documentation, completions, LSP and compatibility tooling |
| W9 advanced library ergonomics | global options, aliases, value-source policy, richer help, command indexing and large-schema efficiency |

## Reading order

1. STATUS.md
2. DECISIONS.md
3. QUESTIONS.md
4. analysis/current-state.md
5. analysis/source-map.md
6. architecture/end-to-end.md
7. architecture/feature-roadmap.md
8. implementation/README.md
9. checkpoints/README.md
10. verification/README.md

## Authority boundary

This directory is planning authority only.

- Language/runtime semantics remain governed by docs/spec and accepted decisions.
- The proposed process-and-environment decision is not silently promoted by this plan.
- Canonical implementation programs belong under docs/implementation once implementation is authorized.
- Existing toolchain/executable-product specifications remain authoritative where they already rule command contracts.

## Completion definition

This plan is complete when all of the following are demonstrated:

1. packages/cli builds and its package-owned test suite executes successfully from its declared Archon manifest.
2. A Telos executable can observe its exact program argument vector independently of host/tool arguments.
3. Both telos run and archon run support the conventional -- boundary and preserve argv ordering and empty/non-UTF-8 behavior according to the accepted process contract.
4. A real Telos program can call a Cli<T> parser over process argv and receive a typed application value.
5. Help/version/usage failures and application exit status have deterministic process semantics.
6. Manual CliArguments remains sufficient; compiler derivation is layered on the same Cli<T> semantics rather than creating a second parser.
7. Registered commands can be invoked only through checked callable authority, never by treating descriptive registration identity as capability.
8. Completion/documentation/inspection products are projections of the same frozen CLI schema.
9. Large CLI schemas remain deterministic and within semantic-analysis/runtime budgets.
