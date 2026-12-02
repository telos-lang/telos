---
id: COLL007
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_PASS
---

# Current state

C1 is active. C00 full performance baseline and retained evidence closure are
still outstanding. D028/D031, bounded/frozen heap mechanics, List splice and
mechanical persistent hash/order paths have advanced. Nominal storage native
classes now exist and canonical Universe compilation and guest bootstrap passed
in P3. Source integration, exact type retention and artifact portability gates
are tracked in the P3 receipt. No public new collection family has been promoted.

See [C1 status](COLL007.C1-foundations/STATUS.md) for the exact evidence,
remaining gates and reproduction commands.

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
