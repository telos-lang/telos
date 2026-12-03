# Architectural contracts

These are the implementation guardrails for C0-C11.

## A — host/program argv separation

The host consumes tool arguments through the explicit -- boundary. The delimiter is not guest data.

## B — native representation is retained until projection

Host tools preserve OsString or information-equivalent data. Exact bytes are never reconstructed by round-tripping through UTF-8 String.

## C — VM has no CLI policy

A VM knows only an ordered argument vector. It does not know option prefixes, help, subcommands, CliSchema, or CliError.

## D — System.args is per-VM

The getter reads VM launch context, never std::env::args. Multiple VMs may expose different argv.

## E — exact byte projection is platform-specified

Unix can preserve OsStr bytes exactly. Windows uses wide arguments and needs an explicit accepted representation before argsBytes is called complete.

## F — scanner remains pure over explicit List<String>

scanner.scan receives schema and textual argv only. Environment, cwd, terminal state, and config files remain outside it.

## G — parsing and presentation cannot diverge

Aliases, globals, defaults, deprecations, and other syntax-level features must exist in schema so help/completion/artifact tooling can see the same behavior.

## H — guest exit is controlled termination

System.exit requests guest termination. It does not kill the embedding process directly.

## I — guest usage errors are not host parser errors

After execution crosses into the guest, CliError is application behavior, not clap::Error.

## J — derivation is library-equivalent

Derived CliArguments must behave like a manual implementation using ordinary package APIs.

## K — passive CLI attributes do not gain conformance authority

@flag, @option, and related metadata remain ordinary Attribute values.

## L — registration description is not invocation authority

CommandDescriptor.target cannot be invoked without the general checked callable bridge.

## M — static inspection never initializes application code

Artifact inspection, completion generation, docs, and compatibility diffing consume compiler-produced descriptive records.

## N — persisted schema is bounded and versioned

CLI_SCHEMA must have explicit schema versions, allocation/depth limits, deterministic encoding, stable identities, and no runtime handles.

## O — one run transport API

telos-cli, Archon, tests, and future embedders install argv through one telos-core API.

## P — C0 evidence precedes integration claims

Cross-layer runtime work cannot obscure package-local manifest/API failures.
