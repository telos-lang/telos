# Optimization work

Choose the subsystem that owns the cost. Check the linked ticket before starting a change. The [workflow register](../../tasks/README.md) distinguishes deferred work, remaining acceptance tests and closed slices. [Measurement records](../../logs/planning/optimization/) and [optimization logs](../../logs/opt/) provide earlier baselines.

| Area | Next decision | Working documents |
|---|---|---|
| Program | Which workload and budget justify a change? | [Priorities](program/STATUS.md), [typing costs and acceptance](program/typing/ACCEPTANCE.md) |
| Compiler | Which parts of package checks can be avoided across edits? | [Coordination](compiler/coordination/STATUS.md), [compilation](compiler/semantic-compilation/STATUS.md), [incremental proposals and budgets](compiler/incremental/evidence-and-latency-budgets.md) |
| Archon | Can a fresh process reuse validated work at a net saving? | [State](compiler/archon/STATUS.md), [outstanding tickets](compiler/archon/tickets/README.md), [measurement protocol](compiler/archon/MEASUREMENT-PROTOCOL.md) |
| Semantics | Which proof, transfer and lookup costs remain after the focused changes? | [Analysis budget](semantic/analysis-budget/STATUS.md), [execution](semantic/execution/STATUS.md) |
| IDE | Where does a warm edit spend time before hint publication? | [Inference and publication](ide/inference/README.md) |
| Runtime | Does canonical evidence layout work repeat enough to justify reuse? | [Plan after Priority 1](runtime/next/layout-decision.md), [execution](runtime/execution/STATUS.md), [intrinsics](runtime/intrinsics/README.md) |
| Data | Which materialization costs justify implementation? | [Evaluation proposals](data/evaluation/STATUS.md) |

Separate build, analysis, compilation and execution times. Record revision, artifact identity, cache state, workload, sample count and timer boundaries. Keep the broader qualification ticket open when a structural change still lacks its required measurements.
