# Planning decisions

These are planning decisions for implementation direction. They do not supersede language/runtime specifications or promote proposed TDRs.

## D1 — packages/cli remains the semantic owner of CLI parsing

Long/short option recognition, clusters, -- termination, positional assignment, constraints, subcommands, help and completion remain ordinary Telos library behavior.

No CLI-specific VM opcode, native parser, or Rust CliSchema mirror is introduced.

## D2 — argv transport is a general runtime capability

The VM receives program argv as launch context independent of packages/cli.

The guest-facing process API is expected to follow the process/environment decision's split:

~~~text
System.args       -> List<String>   lossy text view
System.argsBytes  -> List<Bytes>    exact byte view
~~~

Implementation must wait for or accompany ratification of the owning process/runtime decision; this plan does not silently make a proposed decision normative.

## D3 — host tool argv and guest program argv are different namespaces

The delimiter contract is:

~~~text
archon run [ARCHON OPTIONS] -- [PROGRAM ARGS...]
telos run  [TELOS OPTIONS]  -- [PROGRAM ARGS...]
~~~

The guest observes only PROGRAM ARGS. It does not see the executable path, Archon flags, Telos driver flags, manifest paths, artifact paths, or the delimiter.

## D4 — launch context is immutable per VM

Program argv is copied/owned when constructing or configuring a VM run and is not a live view into process-global Rust state.

Multiple VMs in one process may have different argv. Tests must prove there is no cross-VM leakage.

## D5 — exact bytes are preserved at the boundary

Do not reduce OsString/OS argv to UTF-8 String before the exact representation is captured.

On Unix, exact bytes must survive. On Windows, implementation must define the exact conversion contract consistent with the accepted process TDR and platform string model. System.args may be lossy; System.argsBytes is the preservation path.

## D6 — manual CliArguments is the semantic baseline

Compiler derivation generates the same Cli<T> that a programmer could write manually.

Derivation must not introduce a second scanner, hidden matching semantics, or compiler-only command behavior.

## D7 — @command registration identity remains descriptive

RegistrationTargetIdentity is not invocation authority. Command execution requires a general checked bridge from registration identity to an executable callable/entry authority.

Do not add unsafe lookup-by-name or VM reflection shortcuts solely for CLI.

## D8 — static tooling consumes descriptive schema without executing application initialization

Completion generation, documentation, inspect, LSP and compatibility diffing should consume persisted compiler-produced CLI schema products when available.

Static tooling must not run user constructors or module initialization just to learn flags.

## D9 — schema is the single presentation authority

Help, completion metadata, generated command documentation and compatibility analysis are projections of CliSchema (or its persisted descriptive form). No second command model should drift from parsing semantics.

## D10 — process exit is runtime-owned

System.exit belongs to the process/runtime surface. packages/cli may expose a conventional mapping from CliOutcome/CliError to desired status if that improves ergonomics, but it must not emulate process exit through errors or host variables.

## D11 — package correctness precedes integration

Before W1-W9, C0 must demonstrate:

- manifest source worlds point to real paths;
- public decoder/build APIs agree;
- package check succeeds;
- runtime tests execute;
- scanner and schema stay within semantic-analysis budgets.

## D12 — performance optimizations must preserve ownership boundaries

Indexing command children, reducing snapshot copies, or splitting scanner functions are library implementation details. They must not push schema interpretation into Rust.
