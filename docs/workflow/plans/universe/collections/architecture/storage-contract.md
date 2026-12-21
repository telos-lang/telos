# Reusable storage contract

## Problem

A B-tree node wants contiguous, bounded storage with runtime occupancy. Existing Universe types do not exactly satisfy both mutable and persistent needs:

- `Buffer<T>` has the right bounded/initialized-prefix shape but is mutable.
- `Vector<T,N>` is immutable but its extent itself is static.
- `Array<T>` has runtime extent but mutable elements.
- `List<T>` is dynamically resizable and exposes unnecessary behavior.

The wrong response is to add a native `BTreeNode`.

The right response is to identify a reusable storage abstraction.

## Required semantic capabilities

### Mutable builder/storage

A mutable bounded store needs:

- capacity chosen either statically or at construction;
- initialized-prefix length;
- `at`, `set`, `push`;
- insert/remove within the initialized prefix;
- efficient shift left/right;
- split/copy ranges;
- no exposure of uninitialized values;
- correct mutation/write barriers.

### Immutable sealed storage

A persistent node needs:

- immutable contents after publication;
- runtime length;
- O(1) indexed read;
- cheap iteration;
- compact GC tracing;
- ability to be created from mutable storage without re-running user callbacks;
- ideally ownership transfer/sealing when no aliases exist.

A persistent structure must never retain a mutable alias to the same backing storage.

## Preferred conceptual design

The architecture should test a general pair analogous to:

```text
BoundedBuffer<T>         // Object, mutable, runtime len <= capacity
FrozenBuffer<T>          // Value, immutable, runtime len
```

Names are placeholders.

The pair may be internal to Universe initially. If it proves generally useful, promote it deliberately.

### Important distinction from Vector

`FrozenBuffer<T>` would have runtime length. It is not `Vector<T,N>`, whose extent participates in static type identity.

Do not weaken Vector's semantics merely to make B-tree nodes convenient.

## Candidate API

Illustrative only:

```telos
internal class BoundedBuffer<T> is Object {
  size -> Int
  capacity -> Int
  at(_ index: Int) -> T
  set(_ index: Int, _ value: T) -> Unit
  push(_ value: T) -> Unit

  insert(_ value: T, at index: Int) -> Unit
  remove(at index: Int) -> T
  moveRange(_ range: Range, by delta: Int) -> Unit

  freeze -> FrozenBuffer<T>
}

internal class FrozenBuffer<T> is Value {
  size -> Int
  at(_ index: Int) -> T
  iter -> ...
  thaw -> BoundedBuffer<T>
}
```

Do not implement every method natively up front. Start with source loops over primitive indexed access, then promote measured hot mechanical operations.

## Freeze semantics

Two implementation strategies are lawful:

### Copy freeze

Allocate immutable backing storage and copy the initialized prefix.

Advantages:

- simple aliasing story;
- works with current mutable Buffer semantics.

Disadvantage:

- persistent/bulk-builder publication copies.

### Consuming seal / ownership transfer

Move backing storage into an immutable heap object when the mutable builder is uniquely owned or otherwise invalidated.

Advantages:

- excellent bulk-build/freeze path.

Risks:

- requires explicit ownership/invalidation semantics;
- old mutable aliases must not remain usable;
- can accidentally introduce linearity/uniqueness semantics through the back door.

**Planning rule:** implement copy-freeze first unless the repository already has a safe consuming-transfer pattern. Optimize to transfer only under a separate proof-backed plan.

## Persistent node update options

If immutable storage exposes only reads, persistent node changes can be built by:

1. allocate bounded mutable builder;
2. copy old entries;
3. perform bounded edit;
4. freeze.

This is source-level and correct but may copy more than necessary.

Later, generic immutable operations such as `setting` or range-copy constructors can provide one-allocation creation without making BTree policy native.

## Native mechanical primitives

A native primitive is justified when it performs one generic storage operation that would otherwise execute many VM steps.

Examples:

- `copyRange(source, srcStart, destination, dstStart, count)`;
- shift initialized elements within one buffer;
- seal a builder;
- allocate a buffer with validated capacity.

Required properties:

- arguments validated before mutation where failure could expose partial state;
- GC roots remain valid across allocation;
- destination write barriers executed correctly;
- overlap semantics specified (memmove-like or forbidden);
- generic element values copied without invoking user behavior;
- no comparison, split, median, tree-height, or map semantics inside primitive.

## Compiler interaction

Do not make a native bulk primitive the only path to performance.

Potential compiler wins:

- hoist repeated `size/capacity` reads;
- eliminate proven redundant index checks;
- inline internal final storage methods;
- recognize non-escaping builders and reduce allocations;
- scalar-replace temporary range/result products.

All require normal semantic proof.

## GC considerations

Any new heap storage kind requires:

- tracing all initialized element slots;
- ignoring uninitialized capacity;
- correct object relocation/reference treatment under the active heap design;
- tests for values that themselves contain object references;
- mutation barrier coverage;
- no stale references in logically removed slots if the GC traces raw capacity.

Clearing removed slots may be required even when the Telos-visible initialized length shrinks.

## Reuse targets

This substrate should plausibly serve:

- BTreeMap/BTreeSet nodes;
- fixed chunks for Deque;
- small-vector/inline-buffer designs;
- graph adjacency builders;
- parser/compiler worklists;
- compact temporary builders.

If an API only makes sense when explained in terms of B-tree nodes, it is too specialized.
