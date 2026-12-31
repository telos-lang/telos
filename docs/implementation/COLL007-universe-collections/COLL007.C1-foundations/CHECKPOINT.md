---
id: COLL007.C1
kind: checkpoint
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_PASS
---

# C1 — Baseline, evidence and storage foundations

Acceptance: run the C00 baseline, close retained order and key-evidence
soundness gates with canonical dispatch machinery, and demonstrate reusable
bounded/frozen storage under real VM GC, aliasing and artifact behavior.
Independent existing-collection repairs may progress without claiming any
dependent gate is complete.

Active plans: [P1 — Independent foundation slice](COLL007.C1.P1-independent-foundations.md) and [P2 — Indexed access and persistent storage](COLL007.C1.P2-indexed-access-and-persistent-storage.md), and [P3 — Nominal storage and keyed history](COLL007.C1.P3-nominal-storage-and-keyed-history.md).
Original C00/C01/C02 checkpoint designs remain the detailed technical source.

P4 continuation: [Sparse order and bulk construction](COLL007.C1.P4-sparse-order-and-bulk-construction.md).

P5 continuation: [Bulk HAMT and storage verification](COLL007.C1.P5-bulk-hamt-and-storage-verification.md).

P6 continuation: [Structural exactness and vector representation](COLL007.C1.P6-structural-exactness-and-vector-representation.md).

P7 continuation: [Variant metadata and slot projection](COLL007.C1.P7-variant-metadata-and-slot-projection.md).

P8 continuation: [Slot-only structural projection](COLL007.C1.P8-slot-only-projection.md).

P9 continuation: [Variant projection](COLL007.C1.P9-variant-projection.md).

## Retained ordering

[P11](COLL007.C1.P11-retained-order.md) is IMPLEMENTED and FOCUSED_TESTED.
The requested R001 implementation uses the checked bilateral prototype and
an immutable world retained by its activation. New lineages see later
publications. The historical world can outlive publication while a collection
still holds it. No language syntax, storage ownership or GC policy changed.

The [walkthrough](COLL007.C1.P11-walkthrough.md) records the semantic,
compiler, artifact and VM gates. The [handoff](COLL007.C1.P11-handoff.md)
identifies broader qualification work. C2 may use this capability. C00
measurement, remaining storage checks and R006 still have separate gates.
