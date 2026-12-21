# Node layout and storage implementation spec

## v1 logical layout

Stable node capacity defaults:

```text
BTREE_MAX_KEYS       = 31
BTREE_MAX_CHILDREN   = 32
BTREE_MIN_KEYS       = 15
BTREE_SPLIT_INDEX    = 16
BTREE_WORK_KEYS      = 32
BTREE_WORK_CHILDREN  = 33
```

These constants are module-private implementation tuning parameters.

## Why 31 keys initially

- produces 32-way internal fanout;
- structural model shows shallow trees at realistic sizes;
- aligns with powers-of-two child counts without exposing degree;
- gives enough width for cache-friendly scans while remaining small enough to copy.

This is a starting point only. C05 benchmarks may change it.

## Separate key/value/child storage

v1 uses three buffers instead of `Entry<K,V>` products:

```text
keys     FrozenStorage<K>
values   FrozenStorage<V>
children FrozenStorage<Node>
```

Reasons:

- key search does not need to load/materialize values;
- set specialization can omit values later;
- child cardinality has distinct invariant;
- avoids one product object per entry if product representation is not fully flattened in heap storage.

Alternative interleaved entries remain a measured C05 experiment.

## Leaf representation

A leaf still owns an empty immutable children storage value.

Potential later optimization: a specialized leaf class that omits children entirely.

Do not introduce this before profiling; keeping one shape simplifies correctness and iteration.

## Builder representation

`BTreeNodeBuilder` has bounded storage with one extra overflow slot.

Persistent operations use the builder as a transient edit buffer:

```text
immutable node
   │ copy live prefixes
   ▼
builder
   │ edit / split
   ▼
immutable node(s)
```

The first C03 implementation may therefore copy O(B) values for every changed tree level. Since B is bounded, asymptotic complexity stays O(log_B n), but allocation/copy cost will be measured.

## Split exactness

For a 32-key overflow builder and split index 16:

```text
left keys     [0, 16)      = 16 keys
promoted key  [16]
right keys    (16, 32)     = 15 keys
```

For internal nodes:

```text
left children   [0, 17)    = 17
right children  [17, 33)   = 16
```

Both sides satisfy minimum 15-key occupancy.

## Persistent sharing

A split copies the overflowing node's keys/values/child references into two new immutable stores. It does not recursively copy children.

Unchanged child subtrees remain shared.

## Storage failure atomicity

Persistent update must never publish a partially constructed node.

Required builder pattern:

1. allocate all new stores/builders;
2. populate them;
3. freeze each completed store;
4. construct immutable node;
5. only then attach to/new root and return.

If any allocation raises ResourceLimit, all prior persistent values remain unchanged.

## GC

FrozenStorage traces exactly `0..size`.

BoundedStorage traces exactly its initialized prefix. Removal/shift must ensure values outside the logical prefix are not retained as GC roots.

Bulk move primitives must be barrier-correct for every destination slot.

## Future compact layout

After C05, a specialized heap representation could store:

```text
NodeHeader { count, leaf/tag }
Value keys[count]
Value values[count]
ObjRef children[count+1]
```

inside one allocation. That is allowed only if exposed through the same generic storage/node contract or a representation-specialized compiler/runtime path. The source algorithms must not be rewritten in Rust to access it.
