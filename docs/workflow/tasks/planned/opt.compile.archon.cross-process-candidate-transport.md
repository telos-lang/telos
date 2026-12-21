---
ticket_code: T0195
legacy_id: ACQ-041
---

# opt.compile.archon.cross-process-candidate-transport — Cross-process candidate transport

State: **PLANNED**

| Field | Value |
|---|---|
| Priority | P0 incremental |
| Status | Planned; gated by ACQ-040 and ACQ-042. |

## Objective

Produce a checked-body candidate in one Archon process and consume it in a later Archon process through an explicit transport boundary.

## Acceptance

- Producer and receiver are separate processes; no process-local candidate store or copied producer ready state crosses the boundary.
- The receiving `CallableBody` query reports acquisition, zero provider invocations for the acquired request, and the expected avoided recomputation.
- Fall back to the ordinary provider if the payload is absent or corrupt, the version is incompatible, or its authority is stale. Publish nothing from a rejected candidate.
- Source attachments, product fingerprints, and the exact dependency frontier match the receiving inputs.

This ticket establishes transport behavior only. Release timing and positive net savings belong to ACQ-043.
