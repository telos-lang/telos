---
ticket_code: T0190
legacy_id: ACQ-036
---

# opt.compile.archon.source-native-callable-binding-relocation — Source attachment and callable-local identity relocation

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/artifact/export/checked_body_roundtrip.rs holds SourceAttachmentReceipt; artifact/import.rs::import_checked_body_probe_records reconstructs binding records.

**Remaining** Verify exact source bytes, source sites and callable-local binding/expression relocation across independent generations. Reject stale producer/schema receipts and missing source-only attachments.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.



P0, T0094/T0095. ACQ-036 A: explicit single-body ordinal-to-native binding decoder. Ordinary artifact imports keep dense identity. Real Ecom roundtrip V1/V2, native binding/expression identity, supplement and body product fingerprint 3/3 in both cold and edited debug builds (6/6). Complete source attachment authentication, source-index reconstruction and remaining local identity spaces (B) open. No provider installation/persistence or performance qualification. [Analysis](../../plans/optimization/compiler/archon/analysis/source-native-binding-relocation.md) · [Evidence](../../logs/planning/optimization/compiler/archon/evidence/acq-036a-20261208/).

ACQ-036 B — IN_MEMORY_RECEIPT_VERIFIED: trusted producer typed receipt, exact parsed module bytes and AST function coordinates, binding source sites, V2/supplement and graph integrity, detached formal source attachment rebuild. Focused live test passed; real Ecom cold and edited 6/6 receipt/attachment/product parity. Durable producer/schema authentication, portable source generation relocation, source-only completeness and acquisition still open. [Analysis](../../plans/optimization/compiler/archon/analysis/checked-body-source-attachment-receipt.md) · [Evidence](../../logs/planning/optimization/compiler/archon/evidence/acq-036b-20261208/).
