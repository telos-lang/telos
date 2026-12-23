# CLI application platform

See [current verification](STATUS.md#integration-on-849ef0e79) for the
consolidation worktree. The plan below describes the original baseline.
[Run the artifact checks](verification/source-free.sh) after building
both frontends with a shared `CARGO_TARGET_DIR`.

> [T0236 — Complete CLI application platform integration](../../../tasks/open/tooling.cli-application-platform.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


Status: repository-grounded architecture and implementation workspace for making packages/cli the standard command-line application library for Telos programs and completing the runtime, telos, Archon, derivation, registration, artifact, and tooling integrations required for a production-quality CLI platform.

Branch: feat/const-data  
Initial plan commit: 101106a3cfcef7a262f364a8bb674a501611ae40  
Latest source revalidation baseline for this revision: c4a9498eea37fbfab478afa6788c94e05dc7827f

## Mission

The goal is one coherent CLI stack rather than a package-only parser:

~~~text
shell / parent process
        |
        v
host tool parser (telos / archon)
        |
        | exact program argv after --
        v
VM launch context
        |
        +--> System.args       -> List<String>   lossy text projection
        +--> System.argsBytes  -> List<Bytes>    exact projection under accepted platform contract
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
typed application value T
        |
        +--> application logic
        +--> help / version / usage policy
        +--> runtime-owned process termination
~~~

The same descriptive schema should later power compiler derivation, registered command dispatch, artifact inspection, documentation, completion generation, LSP features, and compatibility analysis.

## Core architectural rule

**Rust transports process facts; Telos interprets CLI syntax.**

The VM and host tools must not acquire knowledge of long options, short clusters, subcommands, constraints, CliSchema, Decoder<T>, or application defaults. They transport generic process state such as argv and termination.

Conversely, packages/cli must not fabricate host capabilities. It parses explicit values and projects presentation products. Process argv, environment access, and exit remain runtime/toolchain capabilities.

## Current strengths

The package already has the correct semantic center:

- typed Cli<T> results instead of application-facing string-keyed match maps;
- frozen descriptive CliSchema;
- host-independent parsing from List<String>;
- typed ValueParser<T> and CliValue;
- flags, count flags, typed options, repeated options, defaults, positionals, and rest positionals;
- structural validation and indexed option lookup;
- typed Decoder<T> composition;
- subcommand groups;
- deterministic help and shell-independent completion metadata;
- manual CliArguments;
- passive CLI attribute metadata;
- typed @command registration;
- descriptive CommandCatalog.

These should be stabilized and extended, not replaced by a Rust application parser.

## Workstreams

| Workstream | Responsibility | Primary owner |
|---|---|---|
| W0 | package coherence, executable tests, semantic-budget stability | packages/cli |
| W1 | immutable program launch context | telos-core::vm |
| W2 | System.args / System.argsBytes | Universe + native runtime |
| W3 | telos run -- ... transport | telos-cli |
| W4 | archon run -- ... transport | archon |
| W5 | real typed CLI executable acceptance | cross-layer fixture |
| W6 | process exit and host status propagation | VM + host drivers |
| W7 | deriving CliArguments authority and implementation | language/compiler + cli |
| W8 | derived subcommands + persisted CLI schema | compiler artifact |
| W9 | checked @command execution | ATTR001/callable runtime |
| W10 | global options, aliases, env fallback, richer help/completion | packages/cli |
| W11 | inspect/docs/completion/LSP/compatibility tooling | artifact/tooling |

## Critical path

~~~text
C0 package truth
 |
 v
C1 per-VM launch context
 |
 +----------------+----------------+
 |                |                |
 v                v                v
C2 System argv   C3 telos run     C4 archon run
 |                |                |
 +----------------+----------------+
                  |
                  v
                C5 typed CLI end-to-end
                  |
                  v
                C6 process exit/status
                  |
        +---------+---------+----------------+
        |                   |                |
        v                   v                v
 C7 derivation         C9 command       C10 package
        |              execution        ergonomics
        v                                  |
 C8 CLI_SCHEMA ----------------------------+
        |
        v
 C11 static tooling
~~~

C2, C3, and C4 are sibling patches after C1: they may be implemented in parallel, while C5 requires all three. C7-C11 must not block C0-C6. The first production milestone is a manually constructed typed CLI that can actually receive process argv and return correct process status.

### Baseline versus plan HEAD

The "source revalidation baseline" is the commit whose source contracts were audited. It is intentionally distinct from the later commit that contains this documentation revision. Every implementation session must re-read the live branch before editing; a newer unrelated HEAD does not invalidate the plan if the relevant source blobs are unchanged, but the implementer must prove that rather than assuming it.

## Reading order

1. STATUS.md
2. DECISIONS.md
3. QUESTIONS.md
4. analysis/revalidation-2026-12-03.md
5. analysis/inconsistency-audit-2026-12-03.md
6. analysis/current-state.md
7. analysis/source-map.md
8. architecture/end-to-end.md
9. architecture/contracts.md
10. architecture/feature-roadmap.md
11. implementation/IMPLEMENTER-HANDOFF.md
12. implementation/README.md
13. implementation/patches/C0 through C11
14. checkpoints/README.md
15. verification/README.md
16. verification/traceability.md

## Authority boundary

This directory is a planning/research workspace.

- docs/spec and accepted decisions own language/runtime semantics.
- docs/implementation owns canonical implementation-program lifecycle after authorization.
- The process/environment record remains proposed at this revalidation baseline. This plan does not silently ratify it.
- Existing executable-product/toolchain specifications remain authoritative where they define the host/program -- boundary.
- ATTR001 remains authoritative that registration identity is descriptive rather than executable capability.

## Completion definitions

A **core CLI application platform** claim requires C0-C6: package tests execute, VM argv exists, guest System argv exists, telos and Archon transport arguments, a real Cli<T> executable produces typed values, and process status is deterministic.

A **full CLI platform** additionally requires C7-C11: derivation, source-free schema artifacts, checked registered-command invocation, richer library features, and static tooling.
