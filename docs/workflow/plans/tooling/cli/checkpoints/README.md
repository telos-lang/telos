# Checkpoints

> [T0236 — Complete CLI application platform integration](../../../../tasks/open/tooling.cli-application-platform.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


| Checkpoint | Scope | Exit condition |
|---|---|---|
| C0 | package integrity | Archon check and test execute successfully; manifest/API mismatches resolved; no semantic budget failure |
| C1 | VM launch context | exact argv can be installed per VM and read by runtime tests without leakage |
| C2 | guest process argv | accepted System.args/argsBytes surface returns correct guest values |
| C3 | telos driver | telos run -- args reaches guest exactly |
| C4 | Archon driver | archon run -- args reaches guest exactly in standalone and workspace target paths |
| C5 | typed application | real executable parses System.args through packages/cli into T |
| C6 | process status | help/version/usage/application statuses are distinguishable and preserved |
| C7 | data derivation | deriving CliArguments is behaviorally equivalent to manual construction for supported shapes |
| C8 | static schema | derived CLI schema is source-free inspectable from artifact authority |
| C9 | registered dispatch | @command handler invocation uses checked callable authority and typed argument parsing |
| C10 | standard ergonomics | selected global/alias/env/help/completion features have unified schema semantics |
| C11 | tooling | completion/docs/LSP/diff consumers use one persisted descriptive schema |

## Checkpoint discipline

A checkpoint is not complete because code exists. It requires:

- exact command/test evidence;
- no unrecorded skips;
- negative cases for invalid inputs;
- updates to STATUS.md;
- source/spec references for any semantic choice;
- regression coverage at the layer that owns the behavior.

## C0 special rule

C0 must run before any integration patch is considered complete. If a local branch has additional cli fixes not present at this planning baseline, first reconcile them with the remote branch and update the baseline record rather than assuming they landed.

## Cross-layer acceptance rule

C1/C2 Rust unit tests prove runtime mechanics, but they do not prove application CLI usability.

C5 is the first checkpoint allowed to claim end-to-end CLI readiness because it crosses:

~~~text
shell -> host driver -> VM -> System.args -> packages/cli -> typed T
~~~

## Static tooling rule

C8/C11 tests must include a source-denied or no-initialization path. Static CLI tooling is not complete if it only works by executing the program.


## Canonical dependency DAG

Checkpoint numbers are identifiers, not a required serial execution order.

~~~text
C0 -> C1 -> C2 --\\
          \\-> C3 ----> C5 -> C6
           \\> C4 --/
~~~

After C1, C2, C3, and C4 may proceed in parallel. C5 is the integration join point.

### Decision gates

- **Before C2:** the process TDR must define the exact platform projection for `argsBytes`.
- **Before C6:** the process TDR must be clarified for embedding-safe requested exit and `ensure` semantics.
- **Before C7:** nominal derivation authority for a package-owned trait must be accepted.
- **Before C8:** the `CLI_SCHEMA` wire contract/capability must be approved.
- **Before C9:** the general ATTR001 registration-identity-to-callable bridge must exist.

A checkpoint blocked on one of these decisions must not be completed by locally inventing semantics.
