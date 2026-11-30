# Persistent hash snapshot-iteration escalation

## Current pattern

`Bag` and `Bijection` expose internal `rawKeys -> Array` and implement high-level iteration/algebra/equality/hash in Telos source over that callback-free snapshot.

This has useful properties:

- native traversal performs no user callbacks;
- source layer owns equality/value callbacks and algebra;
- persistent receiver cannot mutate under iteration;
- implementation is simple and deterministic for the receiver's stored order.

Cost:

- O(distinct keys) temporary Array allocation for each snapshot;
- Bag equality/hash/algebra may take multiple such snapshots across operations;
- Bijection iteration/equality/hash likewise.

## Default decision

Keep snapshots until measurement shows they matter.

Do not add `Bag.rawNext` or `Bijection.rawNext` primitives.

## Generic escalation path

If snapshot allocation is material, introduce one callback-free persistent-hash traversal cursor substrate shared by applicable collections.

Conceptual VM/internal object:

```text
PersistentHashCursor
  root
  traversal stack / node positions
  optional order-index cursor
```

Operations:

```text
cursorStart(root/orderRoot)
cursorNextEntry() -> Option<EntryHandle or cached key/value/hash>
```

The cursor returns stored values only. It does not invoke Hash/Eq or source callbacks.

## Semantic ownership

Source collection iterator still decides:

- whether to yield keys, values, entries or repeated Bag members;
- mapped-value callbacks;
- equality/hash accumulation;
- public cursor type and exhaustion law.

## Persistent keyed storage detail

`Map`/`Set` persistent storage already combines a persistent hash trie with an encounter-order index.

A generic cursor should traverse the authoritative logical order rather than exposing hash-trie implementation order when the collection contract preserves encounter order.

Bag/Bijection storage details must be inspected for their own order contract before sharing exactly the same cursor.

## Artifact/GC

Cursor is runtime transient only.

It must trace:

- retained root/order nodes;
- any stack node handles.

No artifact serialization needed.

## Compiler alternative

Before a native cursor, measure whether the compiler can eliminate/collapse snapshot Arrays in nonescaping iteration.

If `rawKeys` produces an Array whose only consumer is one simple loop, an escape-aware bulk traversal optimization may recover some allocation cost without a new heap object.

However, it must not reintroduce user callbacks into native traversal.

## Probe

P14 should measure:

- snapshot bytes/allocation per iteration;
- time spent collecting keys;
- full Bag/Bijection scan cost;
- equality/hash/algebra workloads;
- peak retained memory.

Only implement cursor machinery if snapshot materialization is a meaningful fraction of total cost.
