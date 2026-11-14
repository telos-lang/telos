# Behavior-world refinement

This directory owns the first paper and its paper-specific research record.

## Primary documents

- [paper.md](paper.md) — manuscript.
- [literature-evidence.md](literature-evidence.md) — prior-art and novelty ledger.
- [proof-and-mechanization-plan.md](proof-and-mechanization-plan.md) — theorem and mechanization program.
- [verification-and-results-plan.md](verification-and-results-plan.md) — implementation, evaluation, and evidence plan.
- [probes/](probes/) — historical P01–P25 paper-specific probe packets.
- [infrastructure/](infrastructure/) — P1-specific status and handoff Markdown moved out of the shared probe tree.

Executable research infrastructure remains in [../probes/](../probes/). In particular, the finite dispatch model, Coq kernel sources, runtime trace oracles, and evidence tooling are shared with the typed-interception paper rather than duplicated here.

## Dependency boundary

The paper may depend on the shared dispatch kernel for exact call domains, unique-least arm selection, route-result monotonicity, and certificate checking. Its distinctive theorem layer begins at immutable behavior worlds, retained dependency satisfaction, publication validation, and mixed-world execution.

Typed interception may later depend on the P1 live-world result for escaped or delayed `Proceed`. That dependency does not make interception part of the P1 proof; it is a downstream theorem lift recorded in the shared proof architecture.

## Status rule

Historical statements in the moved probe packets retain their original status. Moving a file does not rerun a command, recertify a proof, or convert authored source into acquired evidence.
