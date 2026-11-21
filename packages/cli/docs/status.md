# Implementation status

## Implemented in this package

- typed `ValueParser<T>` and `CliValue`;
- frozen indexed `CliSchema`;
- host-independent argv scanner;
- flags, count flags, scalar/default/repeated options;
- required/optional/rest positional arguments;
- typed `Decoder<T>` composition;
- `CliBuilder` and `Cli<T>`;
- nested subcommand grouping through typed mapping;
- schema constraints;
- help rendering;
- static completion metadata;
- ordinary `CliArguments` contract;
- passive ATTR001 CLI metadata;
- typed `@command` registration;
- descriptor-only `CommandCatalog`;
- source-level runtime test suites covering the package-owned behavior.

## External integration intentionally not fabricated here

- compiler-owned `deriving CliArguments`;
- automatic sum-type/subcommand derivation;
- `System.args` native implementation;
- Archon program-argument transport;
- process exit propagation;
- executable binding from `RegistrationTargetIdentity`;
- artifact persistence of derived CLI schemas;
- LSP/Phaldoc/Archon consumers.

Those are separate compiler/runtime/toolchain responsibilities and are documented so they can be implemented without changing the package's semantic core.

## Verification policy for the implementation turn

The implementation was reviewed statically against live Telos package conventions and Universe APIs. Tests were authored but intentionally not executed in this turn.
