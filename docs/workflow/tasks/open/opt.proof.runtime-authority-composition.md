---
ticket_code: T0054
---

# opt.proof.runtime-authority-composition — Compose admitted runtime proof authority

Priority: P0 | State: OPEN | Parent: [opt.runtime.typing-authority](opt.runtime.typing-authority.md)

Dependencies: opt.runtime.observability-and-performance-qualification for measurement; coordinate opt.call.preparation-and-conformance-reuse and opt.runtime.type-relations-and-membership.

## Problem and source evidence

Both runtime trait proof and associated projection prefer the composed artifact receiver authority. Both retain a newest-snapshot fallback when that authority is absent.

In `telos-core/src/typing/runtime_conformance.rs`, `reduce_associated_projection_runtime` and `check_runtime_conformance_constraint` first use `artifact_receiver_authority().composed_snapshot()` and then fall back to `semantic_snapshots().next()`. `telos-core/src/typing/registry.rs` checks the authority anchor in `artifact_receiver_authority`.

This ticket isolates a finding from the parent's PARTIALLY CONFIRMED audit verdict. See the [live-tree verification matrix](../../plans/optimization/program/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Audit the fallback callers and their authority requirements. Preserve composed authority for admitted packages and captured generations. Where a fallback is still required, establish its ownership and test the applicable non-artifact path. Verify source-denied multi-package behavior in both installation orders.

## Invariants

Keep proof and executable authority separate; preserve captured generations and fail closed for missing, ambiguous or incompatible authority.

## Acceptance criteria

Run source-denied multi-package conformance and projection tests in both installation orders; test duplicate/missing authority, failed admission and captured-generation behavior. Remove direct newest-snapshot selection from migrated consumers.

## Non-goals

No parallel semantic universe, new proof calculus or global snapshot fallback.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Both functions now prefer composed ArtifactReceiverAuthority and retain a semantic_snapshots().next() fallback. Earlier text claiming only projection migrated is stale. Resolve remaining fallback authority and verify multi-package ordering before closure.

Source anchors: `telos-core/src/typing/runtime_conformance.rs::reduce_associated_projection_runtime, check_runtime_conformance_constraint`; `telos-core/src/typing/registry.rs::artifact_receiver_authority`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.
