# OPT-021: Compose admitted runtime proof authority

Priority: P0 | State: PARTIAL (residual: `reduce_associated_projection_runtime` migrated to `ArtifactReceiverAuthority`; `check_runtime_conformance_constraint` retains `semantic_snapshots().next()`) | Parent: [OPT-001](OPT-001-runtime-typing-authority.md)

Dependencies: OPT-010 for measurement; coordinate OPT-002 and OPT-004.

## Problem and source evidence

Nominal owner routing now has an admitted-prefix authority, but runtime trait proof and associated projection still depend on whichever snapshot is newest.

`telos-core/src/typing/runtime_conformance.rs`: `reduce_associated_projection_runtime` and `check_runtime_conformance_constraint` call `semantic_snapshots().next()`. `telos-core/src/typing/registry.rs` exposes the existing `ArtifactReceiverAuthority`.

This ticket isolates a finding from the parent's PARTIALLY CONFIRMED audit verdict. See the [live-tree verification matrix](../../../../plans/optimization/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Extend the admitted-prefix view with owner-scoped trait declarations, conformance heads, witness plans and projection products. Relocate stable identities into each admitted store before querying and key any reuse to that authority.

## Invariants

Keep proof and executable authority separate; preserve captured generations and fail closed for missing, ambiguous or incompatible authority.

## Acceptance criteria

Run source-denied multi-package conformance and projection tests in both installation orders; test duplicate/missing authority, failed admission and captured-generation behavior. Remove direct newest-snapshot selection from migrated consumers.

## Non-goals

No parallel semantic universe, new proof calculus or global snapshot fallback.
