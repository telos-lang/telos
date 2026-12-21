# Telos optimization

A long-lived engineering workspace for making Telos efficient by construction, then optimizing individual systems against verified workloads.

Baseline: 2026-12-02; worktree `const-data`, branch `feat/const-data`, HEAD `d7cde8d1c` (dirty shared tree). HEAD alone does not identify the working implementation. Record source/build fingerprints for every measured run.

## Objectives and sequence

1. Establish tolerable compilation, installation, execution and memory behavior of substantial Telos packages. Remove global work from local typing operations.
2. Consolidate runtime metadata ownership, resource lifetimes and executable specialization; preserve the semantic laws of the language.
3. Qualify a reproducible release baseline; only then pursue narrower algorithm, representation, interpreter, collections and GC improvements.
4. Publish competitive benchmarks only after correctness and architecture qualification. Internal measurement starts immediately.

| Subplan | Scope | State |
|---|---|---|
| [01 — Initial typing performance](typing/README.md) | Compiler queries, runtime typing, specialization, metadata installation and memory; heavy-package usability | IN_PROGRESS |
| [Runtime execution optimization](../runtime/execution/README.md) | Ecom-driven guest execution: call-site structure, numeric specialization, direct/bound calls, interpreter loop, representation and GC attribution | IN_PROGRESS — opt.call.predecoded-call-sites is closed; attribution and residual runtime tickets remain open |
| Future subplans | Collection/iterator throughput and later advanced compiler/JIT work | Deferred; define from measured evidence |

## Workspace conventions

The [grouped optimization ticket register](tickets/README.md) tracks broader architectural defects, their concrete findings, dependencies and verification gates. Focused tickets may close while their umbrella tickets remain open; achieved improvements and evidence are linked from each ticket.


Each subplan has its own numbered directory containing its mission, current findings, design decisions, ordered tasks, gates, and evidence. Avoid overlapping implementation ownership. The umbrella [status](STATUS.md) is the entry point for progress; detailed state belongs to the subplan.

[logs/](../../../logs/opt/README.md) records **achieved improvements only**: one descriptive system-specific document for each independently verified optimization. Never mix planning, speculative findings or failed experiments into an achieved-improvement entry. Record them in the subplan evidence or journal. Log a structural improvement even when timing is unavailable if its structural claim is verified; distinguish that from measured throughput or memory improvements.

## Authority and working-tree discipline

Language semantics remain owned by `docs/spec/`. Follow [planning workspace conventions](../../README.md): link or promote accepted execution work to `docs/implementation/` when implementation is authorized; do not create a rival numbered implementation lifecycle. Coordinate with [type-system stabilization](../../language/typing/README.md), matching, callable/dispatch/reflection and collections programs. Optimization is not authority to weaken a type rule, erase observable reification, skip package tests, raise budgets to hide repeated work, or publish an incompatible artifact.

Preserve concurrent changes. Never reset, stash, clean, mass-format, or overwrite unrelated work. Use isolated Universe artifacts, build targets and evidence paths as needed. Do not update the canonical Universe just to obtain green results. No production source changes are authorized by workspace preparation alone.

## 2026-12-05 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../compiler/coordination/README.md) records the residual tasks at audit baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. opt.compile.qualification-baseline/014–017/023 coordinate measurement, artifact and package residuals; opt.compile.pre-provider-query-gates–006 own remaining incremental provider locality. Historical findings and evidence below/above retain their original date and scope; neither historical OPEN nor CLOSED labels alone establish current acceptance. See the next-wave status and verification matrix for exact ownership and gates. No fresh release benchmark or production implementation is claimed by this documentation update.

## 2026-12-06 — post-weave ticket reconciliation

The [post-weave evidence index](../../../logs/planning/optimization/program/evidence/post-weave/README.md) records focused rank results and matched Ecom runtime gains. It closes `opt.data.borrowed-string-primitive-access/026/027/032` and `opt.call.predecoded-call-sites`; `opt.runtime.ecom-attribution` remains open because the recorded callable representation counters are zero, and `opt.data.component-field-access-specialization` remains open after Slice A pending a measured Slice B decision. Semantic ticket closures and residual qualification are listed in the [next-wave status](../compiler/coordination/STATUS.md). Broader umbrella tickets remain open when their acceptance extends beyond these child changes.
