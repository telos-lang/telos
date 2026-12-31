# Implementation status

## Package-owned surface implemented

- typed `CliValue` and composable `ValueParser<T>`;
- closed textual choices with duplicate validation;
- frozen, indexed `CliSchema` with explicit requiredness and deep-frozen constraint groups;
- host-independent argv scanner;
- long options, short clusters, attached short values, and `--` termination;
- flags, count flags, typed defaults, optional/repeated/required-repeated options;
- required/optional/rest positionals;
- typed `Decoder<T>` mapping, fallible mapping, validation, and overloaded `decode(...)` (2–8 arguments);
- `CliBuilder` fixed-arity helpers and fluent constraint helpers;
- `CliGroupBuilder<T>` and non-empty nested command groups;
- `Requires`, `Conflicts`, `AtLeastOne`, `AtMostOne`, `ExactlyOne`, and `AllOrNone`;
- truthful help projection including required/repeatable metadata;
- option, positional, and subcommand completion metadata;
- immutable/snapshot observation across schema and raw-match boundaries;
- ordinary `CliArguments` contract;
- passive ATTR001 field metadata;
- typed `@command` registration with static command-name validation;
- invariant-preserving indexed `CommandCatalog`;
- source-level runtime suites for the package-owned behavior.

## Toolchain integration

The compiler elaborates product and sum parsers and emits V2 CLI schemas.
Telos and Archon read those schemas for completions, documentation and
compatibility reports. The VM supplies launch arguments, an environment
snapshot and controlled exit. The package owns decoding and error messages.

See the [platform status](../../../docs/workflow/plans/tooling/cli/STATUS.md)
for current verification and outstanding release gates.
