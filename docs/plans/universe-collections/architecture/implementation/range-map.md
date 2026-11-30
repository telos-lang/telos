# RangeMap stable-order and source-quality migration

## Why RangeMap matters

`RangeMap<K,V>` is the strongest existing proof that persistent balanced-tree policy can live in Telos source.

It is a persistent AVL tree over disjoint intervals, with split/join/removal logic already expressed above the native floor.

That makes it both:

- a precedent to preserve; and
- an existing ordered topology that should adopt C01's stable-order semantics.

## Current soundness issue

RangeMap topology persists results of endpoint comparisons, but current source uses ordinary live bilateral `<=>` through several layers:

```text
RangeMapNode.findPoint
Interval.compareLower
Interval.compareDomain
Interval.isValid
Interval.isEmpty
Interval.contains
Interval.overlaps
Interval.remaindersAfterRemoval
...
```

Changing only `RangeMapNode.findPoint` to FrozenOrder is insufficient.

If an update/search under W1 tree topology invokes current W2 Interval algebra, interval ordering/overlap results can disagree with the structure that was built under W1.

## Required architecture

`RangeMap<K,V>` must retain one `FrozenOrder<K>` exactly like BTreeMap.

All endpoint algebra that participates in RangeMap operations must use that retained capability.

## Evidence-aware interval algebra

Do **not** globally change ordinary `Interval<T>` to freeze an order relation: Interval itself is a plain value and its current methods may legitimately use ordinary live behavior.

Instead introduce an internal reusable helper parameterized by explicit stable evidence.

Conceptual source:

```telos
class OrderedIntervalAlgebra<K> {
  _order: FrozenOrder<K>

  compareDomain(a,b)
  compareLower(a,b)
  compareUpper(a,b)
  isValid(interval)
  isEmpty(interval)
  contains(interval,point)
  overlaps(a,b)
  touches(a,b)
  intersection(a,b)
  remaindersAfterRemoval(source,removed)
}
```

Name is provisional. It may be a namespace/helper Value rather than an Object.

Important property:

> Every finite endpoint comparison delegates to the exact same retained FrozenOrder<K>.

## Why not add comparator arguments to every public Interval method

That would contaminate the general interval API with collection implementation machinery.

The evidence-aware helper is initially internal to ordered persistent structures.

If explicit-order interval algebra proves broadly useful, design a public capability later.

## RangeMap representation

```text
RangeMap<K,V>
  _order: FrozenOrder<K>
  _root: Option<RangeMapNode<K,V>>
  _size: Int
```

Nodes themselves do not need separate evidence; recursive helpers receive the map's algebra/order capability.

This keeps one evidence identity per collection.

## Source migration

### Construction

Empty constructor captures FrozenOrder<K> under `K |= Ord`.

Persistent descendants carry `_order` unchanged.

### Node helpers

Change comparison-sensitive static helpers to accept one algebra/order parameter:

```text
findPoint(order,node,point)
insert(order,node,interval,value)
splitByLower(order,node,pivot)
removeLeftBoundary(order,...)
removeMiddleBoundary(order,...)
...
```

Pure AVL mechanics that do not compare keys remain unchanged:

- nodeHeight;
- balanceFactor;
- create;
- rotateLeft/rotateRight;
- rebalance;
- countNodes;
- structural join once ordering preconditions are established.

### Public operations

Before topology decisions:

- validate interval with retained algebra;
- check overlap/touch with retained algebra;
- derive remainders with retained algebra.

Do not call live `Interval.isValid/overlaps/...` from RangeMap after migration unless those operations are proven comparison-free for the specific path.

## Equality of mapped values

RangeMap currently merges touching neighboring intervals when values compare equal according to its existing value-equality semantics.

Stable key ordering does not imply frozen V equality.

Audit whether the merge decision is allowed to observe latest-world equality or whether persistent normalization also requires stable equality.

This is a separate semantic question from K topology because changing merge behavior can alter future structural shape even if point lookup remains correct.

Preferred initial rule:

- key/endpoint ordering is frozen because it governs search topology;
- value equality may remain ordinary/live if the specification treats merge normalization as an operation-time optimization rather than a persistent semantic equivalence.

Ratify before migration tests freeze behavior.

## Structural validator

Add internal recursive validation:

```text
summary:
  minLower
  maxLower
  height
  entries
```

Check:

- exact cached height;
- abs(balance) <= 1;
- left max lower < node lower < right min lower under FrozenOrder algebra;
- every interval valid/nonempty;
- adjacent in-order intervals do not overlap;
- stored size equals recursive count;
- optional normalization rule for touching equal-valued intervals if canonical.

## Iterator

RangeMap already has lazy source traversal. Preserve it.

Prefer iterator/range operations over `entries -> Array` snapshot APIs where both exist.

Compiler can apply the same cursor devirtualization/scalarization planned for other source iterators.

## Performance

Stable evidence adds one retained capability but should reduce hot dispatch cost after C01 specialization.

Probe P11 measures:

- point lookup;
- insert;
- range removal;
- full iteration;
- comparisons;
- dispatch activations;
- node allocations.

## Representation experiments after semantic migration

Do not rewrite RangeMap onto BTreeMap by default.

Potential later experiments:

### Augmented B-tree for disjoint intervals

Could reduce per-entry node allocation and tree height, but interval split/join/removal logic must be reworked.

### Store subtree endpoint summaries

Could accelerate range removal/overlap but increases update footprint.

### Keep AVL

May remain best if typical maps are small and structural split/join dominates.

Measure.

## Implementation sequence

1. close C01 FrozenOrder;
2. implement internal evidence-aware interval algebra;
3. differential-test it against ordinary Interval under one stable world;
4. add RangeMap invariant validator on current source;
5. add `_order` and thread algebra through every comparison-sensitive helper;
6. add W1/W2 behavior-publication tests;
7. run existing RangeMap test suite;
8. run P11;
9. only then consider representation changes.
