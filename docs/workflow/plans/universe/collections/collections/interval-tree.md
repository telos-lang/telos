# IntervalTree

## Role

`IntervalTree<K,V>` is a future ordered index for **overlapping** intervals and stabbing/overlap queries.

It must remain distinct from existing `RangeMap<K,V>`, whose semantic contract is normalized pairwise-disjoint coverage.

## Core queries

```text
insert interval/value
remove exact entry
containing(point)
overlapping(interval)
firstOverlap(interval)
iterate by lower bound
```

## Representation

Start with an augmented balanced source tree:

```text
node
  interval
  value
  left/right
  height
  maxUpper
```

`maxUpper` summarizes the greatest upper endpoint reachable in the subtree and prunes overlap search.

## Ordering

Primary tree order:

1. lower bound;
2. upper bound;
3. stable insertion discriminator only if duplicate identical intervals with distinct values are permitted.

Use retained stable ordered evidence. Interval endpoints may not be reinterpreted after behavior publication.

## Why not BTreeMap<Interval,V>

A plain sorted map cannot prune overlapping intervals efficiently because lower-bound ordering alone does not tell whether an earlier subtree contains a long interval crossing the query.

An augmented B-tree is a later representation option, but the augmentation is semantically required either way.

## Source-first rule

Tree policy, max-upper maintenance, and overlap traversal remain Telos source.

Reusable assistance:

- FrozenOrder;
- immutable dense node storage if an augmented B-tree is later chosen;
- product scalar replacement;
- final getter projection.

## Tests

- nested intervals;
- identical boundaries;
- disjoint intervals;
- one long interval crossing many small intervals;
- open/closed endpoint edge cases;
- randomized differential queries against linear scan;
- invariant validation of maxUpper and balance.
