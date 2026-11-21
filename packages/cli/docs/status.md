# Implementation status

## Package-owned surface implemented

- typed `CliValue` and composable `ValueParser<T>`;
- closed textual choices with duplicate validation;
- frozen, indexed `CliSchema` with explicit requiredness and deep-frozen constraint groups;
- host-independent argv scanner;
- long options, short clusters, attached short values, and `--` termination;
- flags, count flags, typed defaults, optional/repeated/required-repeated options;
- required/optional/rest positionals;
- typed `Decoder<T>` mapping, fallible mapping, validation, and `decode2` … `decode8`;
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

## Intentionally external integration

The package does not fabricate capabilities owned by the compiler/runtime/toolchain:

- compiler-owned `deriving CliArguments`;
- automatic data/sum-type command derivation;
- `System.args` / byte-argv native surfaces;
- Archon program-argument transport;
- process exit propagation;
- executable binding from `RegistrationTargetIdentity`;
- artifact persistence of derived CLI schemas;
- LSP, Phaldoc, and shell-script generators.

These can layer on the existing descriptive schema and typed parser without changing its semantic core.

## Verification status

This improvement pass was statically audited against the live Telos, Universe, collection, callable, and ATTR001 surfaces. Test source was expanded alongside the implementation; no build/test execution was used as evidence in this pass.
