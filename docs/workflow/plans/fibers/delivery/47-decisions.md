# Decisions that need review

[Design index](../README.md) · 47 · Proposed contract

## Direction fixed for this plan

Retain cooperative stackful execution, typed suspension and continuation abstractions, and a programmable public execution boundary. Permit applications to implement their own scheduling and communication models using ordinary Telos. Keep type-system work to essential correctness and existing contracts, especially mutable flow facts and runtime type evidence. Focus on execution speed, bounded resource cost, composition and substitutable policy.

This direction does not ratify every public spelling, representation or ordering choice. The [specification root](../../../../../docs/spec/README.md) remains authoritative. The following choices are concrete defaults for design review. Each row identifies a condition that would require revisiting the decision.

| Question | Proposed decision and reason | Review before |
|---|---|---|
| Where does data cross a switch? | [Opaque control and typed cells](../typing/13-typed-execution.md) keep native signatures small. A direct typed bridge could save allocations. | Freezing the primitive ABI. Compare cell retention, inference and reflection. |
| Who can enter or stop an execution? | [One-shot rights](../execution/07-authority.md) and [discontinuation](../execution/11-unwind.md) enforce temporal validity with ordinary aliases. | Publishing handles. Demonstrate cleanup that suspends and refusal through old aliases. |
| Does the old root pump change? | [Target-aware await](../scheduling/18-progress.md) may return earlier than existing drains. Preserve the independent compatibility surface. | Switching default root behavior. Decide which detached failures must surface at each boundary. |
| How do errors become visible? | Preserve the one [diagnostic occurrence](../universe/27-failures.md). Existing names and new diagnostic identities can coexist only under the diagnostic migration. | Exporting public signatures that mention the future occurrence type. |
| When can a task relinquish execution? | [Explicit checkpoints](../scheduling/22-fairness.md) preserve existing interleaving rights. A busy uncooperative task can starve its siblings. | Adding a checkpoint to any previously immediate public operation. Check flow and resource invariants. |
| How does scope failure propagate? | [Fail-fast with joined cleanup](../universe/31-supervision.md) by default. A separate collecting policy allows independent failures. | Publishing scope exit, secondary failure ordering and cancellation recovery semantics. |
| Who can settle a result? | Separate observation and production [rights](../universe/25-futures.md) for new APIs. Existing clients can still own mutable futures. | Restricting any existing constructor, selector, or callable reference. |
| How do simultaneous offers compete? | [Commit once](../execution/08-waits.md), then deliver. Rotate across already eligible [selection cases](../communication/35-selection.md). | Promoting ready-order, timeout ties, resource handoff and losing-interest semantics. |
| How fast must the default be? | Preserve a public reference driver. Admit [native acceleration](../performance/42-fast-path.md) only with complete semantic and performance evidence. | Selecting budget constants, stack layout or any default optimization. |

## What would change the recommendation?

A demonstrated inability to keep generic evidence through a switch is a correctness blocker. A slow wrapper under matched workloads is evidence for a different representation. Neither alone justifies a new language feature. When two alternatives differ in observable semantics, record the smallest example where they diverge and obtain an explicit decision at the owning specification before adopting either.

Prior project records can guide investigation. Consult [CONC002](../../../../../docs/implementation/CONC002-concurrency-control-and-failure-observability/PROGRAM.md) for history and [current task ownership](../../../../../docs/workflow/tasks/README.md) before dispatch. Do not infer that a proposed default has shipped from its inclusion in this directory.
