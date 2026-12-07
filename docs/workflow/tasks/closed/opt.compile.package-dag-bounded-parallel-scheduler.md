# OPT-023: Schedule the package DAG with bounded parallelism

Priority: P0 | State: CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending OPT-010) | Parent: [OPT-016](../../open/optimization/OPT-016-package-build-scheduling-and-incrementality.md)

Dependencies: OPT-010 for stage counters; independent of OPT-024.

## Current source reconciliation — 2026-12-05

Baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. Keep functional structural closure; residual task narrows worker receipt injection and coordinates memory-aware scheduling. Residual execution/qualification: [SCN-017](../../open/semantic-compilation-next-wave/SCN-017-package-dag-locality.md). The original source findings below describe the historical baseline, not a claim that all original defects still exist. No new runtime measurement is asserted.

## Problem and source evidence

Independent dependency subgraphs build serially even when more than one job is configured.

`archon/src/scheduler.rs`: `WorkspaceBuildExecutor::compile_libraries`; `archon/src/build.rs`: `Builder::build_libraries`. Both iterate build work serially.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../../../../plans/optimization/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Schedule only ready nodes from the dependency graph, bound workers by jobs and explicit memory policy, and coalesce identical exact package states. Publish and report outcomes in a deterministic graph order.

## Invariants

Do not start dependants after prerequisite failure or publish partial package outputs. Preserve jobs=1 behavior, package locks and diagnostic provenance.

## Acceptance criteria

Use chain, diamond, independent branches, shared dependency and failure cases; compare digests, deterministic reporting and jobs=1. Measure concurrency and peak memory at multiple worker limits.

## Non-goals

No semantic incremental reconstruction or speculative scheduling of unready dependencies.
