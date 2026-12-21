# Ordering evidence and DispatchWorld stability

## Why this is a semantic gate

A B-tree does not merely call comparisons transiently. It **stores the consequences of past comparisons in its topology**.

Suppose keys `a < b < c` are inserted under world W1. The tree shape encodes that order. If a later behavior publication produces world W2 where the effective `<=>` behavior orders `c < a`, a lookup using ordinary live sends can walk the wrong branch even though every individual send is locally lawful.

Therefore:

> A sorted collection needs a comparison relation whose lifetime is at least the lifetime of the tree topology built from it.

The current authoritative specs say ordinary bilateral sends capture the latest DispatchWorld. That is insufficient by itself.

## Requirements for a solution

The retained ordering mechanism must:

1. preserve the total-order laws required by `Ord`;
2. keep Equal consistent with the map's key-equivalence classes;
3. compare every key admissible to `K`;
4. remain stable across every operation on the same map value;
5. support persistent descendants without silently changing relation;
6. have a clear rule for newly published behavior;
7. compose with reflection/capability semantics rather than bypassing them;
8. allow compiler specialization only when the same evidence is retained.

## Candidate A — frozen ordering evidence

At map construction, derive an opaque comparison capability from the admitted `Ord<K>` evidence. The capability retains the effective comparison behavior/inventory from one world.

Every map operation uses that retained capability rather than initiating a fresh ordinary live `<=>` send.

Conceptually:

```text
FrozenOrd<K>
  compare(left: K, right: K) -> Ordering
```

This need not be a user-visible type. It could be a semantic/runtime capability built from existing frozen-family machinery.

### Advantages

- map topology remains valid;
- behavior publication does not globally block;
- persistent descendants naturally share the evidence;
- compiler can specialize against a stable capability.

### Questions

- bilateral operators may involve left and reflected-right candidates; the frozen evidence must capture the whole effective comparison recipe, not one method pointer;
- subtype/runtime-class behavior must be accounted for;
- newly published subclasses/arms must have explicit admission behavior;
- reflection of the collection should not accidentally expose implementation evidence.

## Candidate B — publication compatibility lease

A live BTreeMap retains a proof dependency. Publication that could alter the effective order for its `K` is rejected while the dependency is live.

### Advantages

- map operations can keep using ordinary live sends;
- no alternate comparison activation semantics.

### Disadvantages

- publication becomes globally constrained by arbitrary live collection values;
- proving semantic compatibility of a replacement is generally impossible, so rejection must be conservative;
- GC/liveness now affects whether behavior publication succeeds;
- a long-lived map can effectively freeze a broad method family.

This is technically coherent but operationally unattractive.

## Candidate C — require final/non-replaceable comparison

Restrict BTreeMap keys to an order whose implementation is statically final.

### Advantages

- easiest optimization story.

### Disadvantages

- weak developer experience;
- does not match ordinary `K |= Ord`;
- adds a new capability distinction merely for one collection family;
- excludes useful user-defined types unnecessarily.

Reject as the default design.

## Candidate D — comparator object supplied by user

Store a comparator value in the map.

This is useful as a future feature but does **not automatically solve stability**. If the comparator's method body performs live sends, behavior can still change. A stable comparator capability would itself require frozen/exact semantics.

## Recommended direction

**Prefer Candidate A: a frozen/canonical ordered-key evidence capability derived from `Ord<K>`.**

This mirrors the important conceptual property already present in hash keyed collections: the collection consumes canonical key evidence rather than casually substituting ordinary public equality on every operation.

The specification should define that BTreeMap's key relation is the retained ordering evidence associated with the map, and that `Ordering::Equal` under that evidence defines duplicate classes.

## Required investigation before ratification

C01 must answer:

1. What semantic product currently represents admitted trait evidence for `K |= Ord`?
2. Can existing `FrozenFamily` / `UnboundFrozenFamily` represent the full bilateral `<=>` route?
3. How does generic `Self` fixing interact with a retained comparison capability?
4. What happens for subclass values inserted after the map is constructed?
5. Can persistent map children share evidence by reference/value without changing public equality?
6. Can artifacts serialize/materialize the evidence, or must it be reconstructed from a stable descriptor?
7. Does static evaluation of a BTreeMap require the same evidence model?

## Ratification test cases

The eventual semantic decision needs tests for:

- comparison method publication after map creation;
- old map lookup after publication;
- new map construction after publication;
- persistent child map derived before/after publication;
- equal-but-not-identical keys;
- subclass keys if `K` admits them;
- reflected bilateral candidate replacement;
- artifact freeze/load preserving the map's comparison relation;
- compiler specialization agreeing exactly with unspecialized execution.

Until these have an architectural answer, BTreeMap can have a local research prototype but not a production semantic contract.
