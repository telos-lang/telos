---
id: COLL007
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# Current state

[C3.P1](COLL007.C3-persistent-sequence-and-utilities/CHECKPOINT.md)
integrated the independent collection families, map utilities, six iterator
adapters, sequence algorithms and Rope in the working Universe. The
[walkthrough](COLL007.C3-persistent-sequence-and-utilities/COLL007.C3.P1-walkthrough.md)
records source, artifact and package test results and the tuple evidence fix.

[C1.P11](COLL007.C1-foundations/COLL007.C1.P11-walkthrough.md) implements
R001. Both comparison orientations retain the acquisition world through
publication and GC. [C2.P1](COLL007.C2-ordered-collections/CHECKPOINT.md)
integrates the sorted maps, sets, heaps, stable priority queues and ordered
algorithms. The checked-in toolchain image is unchanged.

C00 measurements, remaining storage qualification, R006 hash evidence and
the wider property and performance matrices remain open.

## Earlier C1 results

These entries describe their original worktrees and verification dates.

P4: sparse order pruning, subtree skipping and bulk cached-hash order build
implemented and native tested. Both exploratory churn and retained-memory
probes passed. Automatic compaction remains disabled; C02 portability and
public family promotion remain open.

P5: direct bulk HAMT construction, collision allocation reduction and
corrected heap estimates implemented. C02 storage probe added; promotion and
portability gates remain open.

P5 checked storage source probe blocked on semantic diagnostics (exit 65);
no new collection family promoted.

P6: runtime structural sum exactness and mixed immutable graph traversal
implemented; PersistentVector product-data draft adapted. Exact nested
Option evidence, component privacy, generated getters and checked storage
source verification remain open (TASK-0453–0456).

P7: generated variant metadata, exact-case receiver specialization and slot-only product constructor addressing advanced; baseline diagnostics localized. See C1 P7 receipt.

P7 final focused result: 45 distinct passing tests. All three P6 ADT regressions recovered.

P8: slot-only projection and static iteration advanced. See C1 P8 receipt; full projection privacy and collection promotion remain open.

P8 focused results: 8 distinct passing tests; reflection fixture project conversion awaits execution.

P9: variant slot-only payload projection and metadata authority kernel advanced. See C1 receipt.

P9 final: 74 distinct focused passes. Runtime variant complete-state exactness and visible-only match verified.
