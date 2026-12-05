# OPT-024: Reconstruct package-owned incremental semantic state

Priority: P0 | State: CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending OPT-010) | Parent: [OPT-016](OPT-016-package-build-scheduling-and-incrementality.md)

Dependencies: OPT-005 query locality; OPT-010 instrumentation; no hard dependency on OPT-023.

## Problem and source evidence

Changed-source executable builds fall back to a cold compile even when dependencies have not changed.

`telos-core/src/toolchain/execute.rs`: `build_package_artifact_incremental` records `package-owned mutable query reconstruction is not yet available` and takes the cold path.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Restore a private package-owned query workspace over the validated immutable dependency prefix; compare source/module fingerprints, invalidate exact dependent products and reuse unaffected package-owned authority. Record why a cold fallback was necessary.

## Invariants

Never mutate dependency snapshots; preserve canonical IDs, frozen publication products, environment provenance and cancellation atomicity.

## Acceptance criteria

Compare cold and retained builds across body, signature, dependency, add/remove and failed-edit cases. Check semantic fingerprints, diagnostics, executable behavior and invalidation counts.

## Non-goals

No scheduler redesign, reuse of stale IDs across stores or best-effort incremental publication.
