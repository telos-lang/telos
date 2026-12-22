---
ticket_code: T0194
legacy_id: ACQ-040
---

# opt.compile.archon.portable-checked-body-candidate-payload — Portable checked-body candidate payload

State: **PLANNED**

| Field | Value |
|---|---|
| Priority | P0 checked value |
| Status | Planned; ACQ-039 did not implement this work. |

## Objective

Replace the process-local `Arc<CallableAnalysis>` candidate with a bounded, compiler-private portable payload that can be reconstructed and validated by another process.

## Requirements

- Carry the checked body, source and callable attachments, input/product fingerprints, and the complete typed dependency frontier needed for later validation.
- Reject malformed, incomplete, unsupported, duplicate-conflicting, or over-budget payloads before publication.
- Keep process-local `TypeId`, `Arc<CallableAnalysis>`, producer `SemanticDb` ready state, and other process-local identities out of the payload.
- Keep the ordinary artifact format and default compiler path unchanged until a separate policy gate approves reuse.

## Dependencies and acceptance

Depends on ACQ-039's verified query-boundary fallback. Must pass exact reconstructed-product, source-attachment, and dependency-frontier parity tests. This ticket does not define cross-process transport or production eligibility.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/db/query.rs::DetachedCallableBodyCandidate retains an Arc<CallableAnalysis>. artifact/export/checked_body_roundtrip.rs reconstructs selected values into a fresh TypeStore for diagnostics.

The roundtrip is not a bounded portable candidate payload with complete typed frontier authority. Keep malformed and unsupported forms fail-closed; transport remains a separate gate. No tests or builds were run for this review.

## Plan ownership

[Plan](../../plans/optimization/compiler/archon/README.md) · [Ticket register](../../plans/optimization/compiler/archon/tickets/README.md)
