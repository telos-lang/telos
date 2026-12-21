# Implementation plan

Start a fresh implementation session with [IMPLEMENTER-HANDOFF.md](IMPLEMENTER-HANDOFF.md), then open the active patch document below.

Each checkpoint has a patch-grade document with exact source targets, ordered edits, invariants, forbidden shortcuts, tests, and exit criteria.

| Patch | Document | Purpose |
|---|---|---|
| C0 | patches/C0-package-coherence.md | package manifest/API truth, tests, semantic budget |
| C1 | patches/C1-vm-launch-context.md | immutable native program argv per VM |
| C2 | patches/C2-system-argv.md | guest System.args / argsBytes |
| C3 | patches/C3-telos-run.md | telos run -- argv transport |
| C4 | patches/C4-archon-run.md | Archon run-specific argv transport |
| C5 | patches/C5-typed-cli-e2e.md | shell -> host -> VM -> cli -> typed value |
| C6 | patches/C6-process-exit.md | controlled guest exit and host status |
| C7 | patches/C7-cliarguments-derivation.md | derivation authority + product-data derivation |
| C8 | patches/C8-cli-schema-artifact.md | derived subcommands + source-free CLI_SCHEMA |
| C9 | patches/C9-command-execution.md | checked @command invocation |
| C10 | patches/C10-package-features.md | standard-library quality CLI features |
| C11 | patches/C11-tooling.md | inspect/docs/completion/LSP/compatibility consumers |

## Sequencing

C0 precedes all runtime work. C1 precedes C2-C4. C2-C4 precede C5. C5 is the first checkpoint allowed to claim real application CLI readiness. C6 completes process behavior. C7-C11 layer on top and must not block the manual path.

## Execution discipline

After each patch:

1. run the patch's focused tests;
2. run every stated regression gate;
3. update STATUS.md with branch HEAD, commands, counts, failures, and unrun suites;
4. do not mark a checkpoint complete from source inspection alone.

The next implementer should work C0 only unless C0 has landed by then.


## Canonical dependency graph

The authoritative ordering is:

~~~text
C0 -> C1 -> { C2, C3, C4 } -> C5 -> C6
~~~

C2/C3/C4 are sibling patches and may be implemented in parallel. C5 requires all three. C7-C11 layer on top and must not block the manual CLI path.

## Source-fact discipline

Patch documents use four authority levels:

1. **source fact** — verified in the revalidation baseline;
2. **accepted specification** — normative repository contract;
3. **plan recommendation** — preferred implementation direction;
4. **open decision** — must be resolved before implementation can claim completion.

Implementers must not silently promote levels 3 or 4 into level 1 or 2.
