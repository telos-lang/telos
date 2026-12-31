---
id: COLL007.C2
kind: checkpoint
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# Ordered reference collections

[Plan P1](COLL007.C2.P1-ordered-collections.md) covers the C03 reference
tree, C04 peers and the ordered operations shared with C3. Its prerequisite
is [retained ordering](../COLL007.C1-foundations/COLL007.C1.P11-retained-order.md).
The accepted baseline for a mutable map is a root and a mutation version.
Set operations share the map's balancing implementation.

The compiler needs the exact declaration binder when forwarding a header
witness. A separate inherent extension redeclared the map's key parameter
and failed with `UnresolvedSource` on calls from `validateInvariants` and
`thaw`. Keep those operations on the owning declarations. The validator
still checks each adjacent key and both sides of each separator through
the retained order.

## P1 integration

P1 is IMPLEMENTED and FOCUSED_TESTED. All 30 package tests passed.
The ordered consumer ran from source and from the rebuilt image. The
internal validator and independent model passed in an isolated source run.

Maps and sets share one path-copying tree over the existing dense storage.
Mutable edits publish the replacement root and advance the version only
on a change. Collection from an arbitrary input uses a mutable builder
followed by freeze. Heaps and queues share sift logic. Priority ties use
the oldest serial. Ordered algorithms acquire their own order per call.

The [walkthrough](COLL007.C2.P1-walkthrough.md) records the public tests,
private invariant checks and source and artifact consumers.
The [handoff](COLL007.C2.P1-handoff.md) separates the remaining property
matrix and measurements from this focused integration.
