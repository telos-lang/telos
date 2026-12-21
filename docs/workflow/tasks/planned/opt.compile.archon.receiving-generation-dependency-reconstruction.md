---
ticket_code: T0196
legacy_id: ACQ-042
---

# opt.compile.archon.receiving-generation-dependency-reconstruction — Receiving-generation dependency reconstruction

State: **PLANNED**

| Field | Value |
|---|---|
| Priority | P0 semantic |
| Status | Planned; ACQ-039 did not implement this work. |

## Objective

The receiver must build its own authority. Producer `Ready` state and copied fingerprint-only entries cannot supply it. Resolve every portable checked-body frontier edge against current receiving-generation authority.

## Acceptance

- The receiver independently reconstructs or authenticates the authority needed for every dependency edge.
- Reject the candidate before publication when an edge cannot be resolved, is stale, conflicts with another source, uses unsupported semantics, or differs from the producer fingerprint.
- Accepted candidates preserve the exact observed frontier and body product fingerprint.
- Tests cover the current Ecom authority gaps: 45/55, 51/95, and 33/69 fingerprint-only dependencies.

This is a correctness prerequisite for ACQ-041 transport qualification; it does not authorize persistent storage or default-on acquisition.
