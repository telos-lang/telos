---
id: COLL007.C2.P1
kind: plan
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# Integrate the ordered families

Use the [reference tree](../../../workflow/plans/universe/collections/checkpoints/C03-reference-btree.md)
and [correctness matrix](../../../workflow/plans/universe/collections/verification/correctness.md).

1. Verify the source mirrors, then install the persistent map, versioned
   mutable map, set projections, range cursors and interval operations.
   Keep tree nodes, storage and ordering capabilities outside the facade.
2. Share one sift implementation between binary heaps and stable priority
   queues. Capture once per invocation for sorting, bounds and extrema.
3. Test saved versions across splits and merges through public imports.
   Check duplicate keys, mutation and FIFO priority ties. Compare the tree
   with a sorted list in an isolated Universe. Replace key behavior at
   runtime and check old and new lineages after forced collection.
4. Build incrementally and verify consumers from source and from a separate
   builtin image. Record broader verification separately.
