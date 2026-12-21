---
ticket_code: T0057
---

# opt.semantic.package-owned-incremental-reconstruction — Reconstruct package-owned incremental semantic state

Priority: P0 | State: CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification) | Parent: [opt.compile.package-build-scheduling-and-incrementality](../open/opt.compile.package-build-scheduling-and-incrementality.md)

Dependencies: opt.compile.incremental-query-locality query locality; opt.runtime.observability-and-performance-qualification instrumentation; no hard dependency on opt.compile.package-dag-bounded-parallel-scheduler.

## Current source reconciliation — 2026-12-05

Baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. Keep package resumption structural closure. Cross-process body evidence/value availability and dependency-change reuse are separate residual work. Residual execution/qualification: [opt.semantic.callable-body-evidence](../open/opt.semantic.callable-body-evidence.md), [opt.semantic.body-value-reuse](../open/opt.semantic.body-value-reuse.md). The original source findings below describe the historical baseline, not a claim that all original defects still exist. No new runtime measurement is asserted.

## Problem and source evidence

Changed-source executable builds fall back to a cold compile even when dependencies have not changed.

`telos-core/src/toolchain/execute.rs`: `build_package_artifact_incremental` records `package-owned mutable query reconstruction is not yet available` and takes the cold path.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../../plans/optimization/program/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Restore a private package-owned query workspace over the validated immutable dependency prefix; compare source/module fingerprints, invalidate exact dependent products and reuse unaffected package-owned authority. Record why a cold fallback was necessary.

## Invariants

Never mutate dependency snapshots; preserve canonical IDs, frozen publication products, environment provenance and cancellation atomicity.

## Acceptance criteria

Compare cold and retained builds across body, signature, dependency, add/remove and failed-edit cases. Check semantic fingerprints, diagnostics, executable behavior and invalidation counts.

## Non-goals

No scheduler redesign, reuse of stale IDs across stores or best-effort incremental publication.

## Follow-up implementation detail (2026-12-05)

Package resumption structural closure does not close S10/S12/S13. See [opt.artifact.executable-cache-decision](../open/opt.artifact.executable-cache-decision.md). Revalidated at `2c6cce5e0994daae51f56980eff5a280ebaa32bf`; this is source/planning reconciliation, not new measured evidence.
