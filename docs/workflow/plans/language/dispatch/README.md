# Callable, dispatch and reflection completion

> [T0230 — Complete typed dispatch and reflection migration](../../../tasks/open/lang.dispatch-and-reflection.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


Status: planning workspace; not a second normative specification or implementation lifecycle.
Worktree: /Users/altunhasanli/telos-lang/.worktrees/const-data; branch feat/const-data.
Baseline is recorded in evidence/baseline.txt. The checkout is shared and dirty.

## Mission
Complete the ratified callable/dispatch/reflection model end to end, not just make the current fixtures compile. Every published Universe declaration, static and dynamic activation, native boundary, reflection observation and artifact must agree with the same canonical semantic identities. Preserve dispatch-world compatibility and optimize only after correctness is demonstrated.

## Reading order
1. [Status](STATUS.md), [decisions](DECISIONS.md), [open questions](QUESTIONS.md).
2. [Current gaps](analysis/current-state.md), [authority and scope](analysis/spec-scope.md).
3. [Universe implementation contracts](architecture/universe.md), [curated type implementation register](architecture/type-implementation-register.tsv), [compiler and VM architecture](architecture/pipeline.md), [authority and portability](architecture/authority-artifacts.md), [module export reconciliation](architecture/module-export-reconciliation.md).
4. [Checkpoint sequence](checkpoints/README.md), [patch ledger](checkpoints/patch-ledger.md), [verification](verification/README.md).
5. [Spec declaration excerpts](../../../logs/planning/language/dispatch/evidence/spec-api-excerpts.md), [type register](../../../logs/planning/language/dispatch/evidence/type-register.tsv), [rule occurrences](../../../logs/planning/language/dispatch/evidence/rule-register.tsv), [source inventory](../../../logs/planning/language/dispatch/evidence/source-declarations.tsv). These are generated review aids, not proof of completion.
6. [Probe workspace](probes/README.md), [scripts](scripts/README.md), [journal](../../../logs/planning/language/dispatch/journal/2026-11-30.md).

## Completion boundary
All core and Universe contracts in callables/, dispatch/, reflection/ plus their type-value, static evaluation, source declaration, product and diagnostic dependencies. Mediation (Invocation, Proceed, Proxy, Transformation, attenuation, forwarding) is included because it is a dispatch consumer. Metadata reflection is included; unrelated module-loader redesign is not. Conceptual API ergonomics not yet ratified are separately gated. No speculative syntax or host-only public API.

Promote accepted checkpoints into docs/implementation using its lifecycle conventions; this workspace is the execution design and evidence staging area. Do not alter specs merely to make current code pass. No code changes or builds were made by the planning pass.
