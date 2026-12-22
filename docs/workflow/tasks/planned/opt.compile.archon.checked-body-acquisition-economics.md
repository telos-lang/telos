---
ticket_code: T0197
legacy_id: ACQ-043
---

# opt.compile.archon.checked-body-acquisition-economics — Checked-body acquisition economics

State: **PLANNED**

| Field | Value |
|---|---|
| Priority | P0 performance |
| Status | Planned; ACQ-039 did not measure release performance or acquisition cost. |

## Objective

Measure the work required to acquire a checked body and compare it with the provider work that acquisition avoids.

## Measurements

Separate candidate load, payload decode, type-store reconstruction, frontier relocation, authority validation, and publication. Compare those costs with provider execution, checking, and post-checking across representative cold and edited workloads.

Use repeatable, matched runs with instrumentation controls and report variability. Do not enable production acquisition unless net savings are positive and correctness gates remain green. ACQ-039's focused provider counter and shadow-install probes are not economic evidence.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/db/query.rs::try_acquire_callable_body_candidate validates and publishes diagnostic candidates. Closed ACQ-039 records query-boundary provider avoidance and fallback.

No matched release acquisition/provider cost comparison is established. Split decode, reconstruction, relocation, validation and publication costs before production policy. No tests or builds were run for this review.

## Plan ownership

[Plan](../../plans/optimization/compiler/archon/README.md) · [Ticket register](../../plans/optimization/compiler/archon/tickets/README.md)
