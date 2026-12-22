---
ticket_code: T0198
legacy_id: ACQ-044
---

# opt.compile.archon.checked-body-eligibility-and-production-policy — Checked-body eligibility and production policy

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/db/query.rs::checked_body_acquisition_enabled is opt-in; selected_checked_body_acquisition_target names three diagnostic targets.

**Remaining** Require a written per-family eligibility and invalidation policy, bounded payload compatibility, eviction and fallback. Compare validated acquisition cost with provider execution before enabling defaults.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.



| Field | Value |
|---|---|
| Priority | P0 policy |
| Status | Planned; gated by ACQ-040 through ACQ-043. |

## Objective

Define which checked-body classes may use acquisition and what evidence permits the mechanism to become part of the default compiler path.

## Requirements

Specify eligibility, invalidation, payload versioning, storage lifecycle, eviction, failure fallback, and compatibility behavior. Require receiving-generation authority and positive acquisition economics before changing default behavior. Keep rejected candidates observationally equivalent to ordinary provider execution.

## Plan ownership

[Plan](../../plans/optimization/compiler/archon/README.md) · [Ticket register](../../plans/optimization/compiler/archon/tickets/README.md)
