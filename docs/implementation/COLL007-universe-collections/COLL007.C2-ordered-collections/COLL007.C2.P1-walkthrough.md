# COLL007.C2.P1 ordered families

This plan follows [retained ordering](../COLL007.C1-foundations/COLL007.C1.P11-walkthrough.md)
on `candidate/foundational-consolidation-20261216` at `201284b75` with
existing local changes. The ten ordered modules match both source mirrors.

## Installed behavior

The [B-tree](../../../../packages/universe/src/collection/btree_map.telos)
uses immutable nodes and bounded builders. Search, splitting, deletion,
borrowing, merging and traversal live in Telos. Replacing an equal key
preserves its first representative. Mutable peers publish a persistent
root and version only after a successful change. Freeze, thaw, clone and
clear preserve the retained comparison. The two set types store Unit in
the same kernel. Persistent collectors build through the mutable peer and
freeze the result.

Declaration methods own the invariant checker and conversions. This keeps
the original key binder through generic forwarding. The public facade
exports collection types and cursors. Validation, storage and order
acquisition stay internal.

[Binary heaps](../../../../packages/universe/src/collection/binary_heap.telos)
and [priority queues](../../../../packages/universe/src/collection/priority_queue.telos)
share a sift engine. The queue resolves equal priorities by serial.
[Ordered algorithms](../../../../packages/universe/src/collection/algorithms/ordering.telos)
capture once per invocation for stable sorting, extrema and binary search.
The Universe now admits Int to PartialOrd and Ord. Float keeps its existing
admission rules. Two generic effect accumulators use the existing
`Chain.empty` factory to keep the full result type during inference.

## Focused results

| Check | Completed result |
| --- | --- |
| [Ordered consumer](../../../workflow/plans/universe/collections/probes/ordered/src/main.telos) | Passed from installed source with release contracts and from the incremental builtin image with source bootstrap denied |
| Adjacent contract and longest-pair consumers | Compiled and executed against the same image with source bootstrap denied |
| [Package tests](../../../../packages/universe/tests/testing/collections/ordered-test.telos) | 30 passed, zero failed, skipped or filtered in a separate Archon consumer using the builtin image |
| [Private tree checks](../../../workflow/plans/universe/collections/source/tests/btree_checks.telos) | Invariants, size and traversal agreed with the independent sorted list after each of 256 deterministic edits. A 640-key tree split and collapsed while a saved root stayed readable. Interval removal preserved the outer endpoints. |
| [Counted ordering checks](../../../workflow/plans/universe/collections/source/tests/ordering_checks.telos) | Sorted runs, ties, bounds, throwing comparisons and callback mutation passed in the same source run |
| [Plan validation](../../../workflow/plans/universe/collections/scripts/validate-plan.sh) | 138 Markdown files checked for links, 32 source pairs compared, 340 Telos files parsed, 325 source documents checked and 21 Rust drafts checked for formatting |

The package tests exercise all 36 combinations of three-key insertion
and removal order, with gap queries and saved cursors. They also exercise
a 129-key permuted tree with a cross-node half-open range. User-defined
keys cover stable ties, identity on replacement and failure before
publication in a map and a heap.

An earlier range test used `while let` with a tuple payload. Package
validation reported `prototype 303 instruction 114 references local slot 6 outside the live frame range 0..6`.
The test now checks each of the 41 expected entries by index and checks
exhaustion twice. The compiler's local-slot issue with the earlier loop
remains unclassified outside this plan. Validation remains enabled.

P1 is IMPLEMENTED and FOCUSED_TESTED. It leaves the checked-in image and
lockfile unchanged. The [handoff](COLL007.C2.P1-handoff.md) lists broader
model and performance work. No workspace or release certification ran.
