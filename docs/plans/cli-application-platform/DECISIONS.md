# Planning decisions

These are implementation-direction decisions for this workspace. They do not supersede accepted specifications or ratify proposed decisions.

## D1 — packages/cli remains the semantic owner of CLI syntax

Long/short option recognition, clustering, positional assignment, constraints, subcommands, help, and completion remain ordinary Telos library behavior.

No CLI-specific VM opcode or Rust parser mirror is introduced.

## D2 — program argv is dedicated launch context

Do not encode argv into VM.host_variables or a magic environment key. Argv is ordered, duplicate-preserving, can contain empty elements, and may contain non-UTF-8 host data.

## D3 — preserve native host representation before projection

The host-facing tail after -- should be Vec<OsString> or an information-equivalent type. System.args is the lossy projection. System.argsBytes must derive from the preserved native representation under an accepted platform contract.

## D4 — launch context is immutable and per-VM

System.args must not call std::env::args at read time. Two VMs in one process may carry different argv and must not leak state.

## D5 — the host delimiter is not guest data

For:

~~~text
archon run --bin server -- --port 8080
~~~

the guest receives exactly:

~~~text
["--port", "8080"]
~~~

No host executable name, Archon flags, or delimiter appears.

## D6 — System process APIs remain runtime-owned

System.args, argsBytes, env, cwd/pid, and exit are general process capabilities. packages/cli consumes them but does not own them.

## D7 — new natives follow the descriptor registry

Current native installation is descriptor-driven through telos-native-macros and telos-core/src/native/{registry,install}.rs. Do not reintroduce manual install tables.

## D8 — System.exit is controlled VM termination

Do not call std::process::exit from the primitive. The VM must surface a typed requested-exit outcome that telos-cli, Archon, tests, and future embedders can handle.

## D9 — manual CliArguments is the semantic reference implementation

Derived behavior must be observably equivalent to manual library construction: schema, help, completion, parse success values, and parse error categories.

## D10 — CLI derivation requires independent nominal-derivation authority

Passive CLI attributes remain ordinary Attribute metadata. They do not gain LayoutDerive, ImplementationDerive, or RegistrationDerive authority merely to create CliArguments evidence.

Before C7, either extend the accepted language-owned derivation set explicitly or establish a general compiler-authorized derivation extension model.

## D11 — avoid casual package coupling in telos-ast

The AST derivation pass currently recognizes a small language-owned set. Hardcoding package-specific CLI semantics into the parser would create a poor dependency boundary. Prefer canonical trait-identity resolution in a semantic/compiler-owned derivation registry if the language architecture permits it.

## D12 — RegistrationTargetIdentity stays non-capability

Command invocation must reuse a general checked registration-identity-to-callable authority. No selector-string reflection or CLI-only bypass is acceptable.

## D13 — static CLI schema should be a dedicated artifact product

Recommendation: add an optional versioned CLI_SCHEMA section rather than overloading ATTRIBUTES, PRESENTATION, or test catalogs.

## D14 — manual dynamic schemas need not be statically inspectable

Static tooling must not execute arbitrary Self.cli code. Initially publish schemas only when the compiler can prove them statically, such as compiler-derived CliArguments.

## D15 — schema is the single presentation authority

Any accepted syntax feature must be represented in schema and therefore visible to parsing, help, completion, artifacts, and compatibility tooling.

## D16 — environment fallback stays outside scanner purity

Recommended precedence is explicit argv > environment fallback > typed default > missing/error. Environment lookup belongs in a value-source/decode layer, not scanner.scan.

## D17 — global options require a command-tree model

Inherited/global options and aliases must be modeled descriptively with deterministic collision/precedence rules, not bolted onto parseGroup as hidden special cases.

## D18 — performance work separates compile cost from runtime cost

Semantic-budget decomposition of large Telos functions and runtime indexing are different problems. Measure and fix each at its owner; do not move parser logic to Rust.

## D19 — C0-C6 are the production critical path

Manual typed CLI applications must run correctly before derivation and tooling become blockers.

## D20 — one canonical transport API

telos-cli, Archon, tests, and future embedders must install program argv through one telos-core API rather than reaching into VM internals or duplicating encoding.
