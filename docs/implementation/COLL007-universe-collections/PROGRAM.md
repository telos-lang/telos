---
id: COLL007
category: COLL
kind: implementation
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# COLL007 — Source-first Universe collections

Authorized 2026-11-30. Design and reference drafts:
[universe-collections](../../workflow/plans/universe/collections/README.md).
Normative authority remains docs/spec. This program consumes COLL006's
existing collection foundation; it does not assert closure of COLL006.C1.
Existing-collection conformance fixes are shared prerequisites, not a second
ownership of the original contextual-literal migration.

## Checkpoints

| Checkpoint | Design mapping | Gate |
| --- | --- | --- |
| [C1 foundations](COLL007.C1-foundations/CHECKPOINT.md) | C00, C01, C02; independent D028/D031/P05 repairs | Reproducible baseline, retained Ord/Hash semantics, reusable storage |
| [C2 ordered reference collections](COLL007.C2-ordered-collections/CHECKPOINT.md) | C03/C04 | R001, C02, source/reference and model tests |
| [C3 persistent sequence and utilities](COLL007.C3-persistent-sequence-and-utilities/CHECKPOINT.md) | C02/C04 | PersistentVector, RingBuffer, comparison-safe heap, other source utilities |
| C4 measurement and optimization | C05/C06 | P01–P19 with semantics and focused verification |

C1.P11 establishes retained ordering for C2.P1 and the comparison-based
utilities in C3. C2 owns the integration and model tests. Remaining C1
foundations and wider C2 and C3 qualification are open. C4 remains planned.
Keep algorithms in Telos and use the checked DispatchWorld mechanisms.
