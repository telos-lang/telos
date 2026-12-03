# Open questions

Ordered by leverage.

## Q1 — What is the dominant current semantic cost on large, successful packages?

The source shows work amplification, but relative impact across inference, relations, publication, static evaluation and lowering must be measured on current successful workloads. Use SCO-014 before changing priority based on intuition.

## Q2 — What exact `TypeData` access pattern allows recursive relation checking without cloning?

Options include variant-specific borrowed accessors, lightweight copied headers plus borrowed child slices, or extracting child IDs before recursive mutation. The chosen design must satisfy Rust aliasing rules without hidden heap clones.

## Q3 — Which inference constraints can be processed monotonically and which require explicit requeue after union/alias/bound changes?

SCO-001 must catalogue every mutation that can make another constraint newly solvable. A worklist that misses a wake-up is a correctness bug.

## Q4 — Can row normalization be memoized by solver epoch without retaining stale alias/substitution state?

Likely yes with per-variable version/epoch numbers, but this must be designed together with rollback checkpoints.

## Q5 — Which snapshot maps currently account for the eight full materializations?

SCO-010 should name each one precisely at implementation time and migrate one root at a time so retained/published ownership stays clear.

## Q6 — What is the minimal sound fingerprint for executable lowering products?

A module-lowering key should not depend on the whole semantic snapshot. It must include exact callable analyses, runtime type roots, call/trait environments, linked interface/materialization facts, compile mode and metadata identity dependencies actually observed.

## Q7 — Which open-world queries can become cross-process persistent first?

Likely callable bodies with exact observed query dependencies are simpler than generic conformance/dispatch proof products. Persistence work should be staged from least world-sensitive to most.

## Q8 — Does compact `QueryId` representation materially improve performance before million-query scale?

Do not assume. Measure memory/key-comparison costs first.

## Q9 — At what point does parsing become the next latency floor?

Incremental parsing is intentionally outside the active ticket set. Revisit only after semantic publication and lowering are change-proportional and parser time is a material fraction of edit latency.

## Q10 — What concurrency unit is deterministic and sufficiently pure?

Potential units: independent callable bodies, module SCCs, proof SCCs, lowering modules. The answer depends on canonical store mutation ownership after SCO-001–SCO-011.
