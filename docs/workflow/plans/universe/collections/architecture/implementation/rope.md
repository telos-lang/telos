# Rope implementation specification

## Layering

Production placement:

```text
packages/universe/src/text/rope.telos
packages/universe/src/text/.telos
packages/universe/src/text/traits.telos       // later Text migration
packages/universe/tests/.../rope-*.telos
```

Initial Rope implementation is ordinary Telos source. No `telos-core/src/primitive/rope.rs`, heap Rope object, or Rope bytecode is permitted.

## Internal source types

```text
RopeNode
  Leaf(text, byteCount, charCount)
  Branch(left, right, byteCount, charCount, height)

Rope
  _root: Option<RopeNode>

RopeChunkIter
  _pending: List<RopeNode>
```

Node getters are immutable/final source properties and are good candidates for ordinary property projection.

## Leaf construction

### Whole String

```text
Leaf(text, text.rawByteCount, text.charCount)
```

String is immutable, so sharing the whole source String is safe.

### Partial String

Do not store Substring in Rope leaves initially.

For a strict subrange:

```text
text.slice(start,end).toString
```

copies exactly the retained bytes into a right-sized String.

This prevents a 10-byte rope leaf from pinning a 100-MiB source String.

## Empty normalization

Represent an empty Rope with `_root = None`.

Never publish zero-byte Leaf nodes or Branch nodes with an empty child.

`join(None,x) = x`, `join(x,None) = x`.

## Metrics

Every node caches:

- byteCount;
- charCount;
- height.

Branch metrics are computed mechanically from children:

```text
bytes = left.bytes + right.bytes
chars = left.chars + right.chars
height = 1 + max(left.height,right.height)
```

These arithmetic operations invoke no user behavior.

## AVL balancing

Balance factor:

```text
height(left) - height(right)
```

Published Branch nodes must satisfy `abs(balance) <= 1`.

Rotations create new Branch values only and retain unaffected child nodes.

### Left-heavy

- if left.left height >= left.right height -> single right rotation;
- otherwise left rotate left child, then right rotate root.

### Right-heavy

Symmetric.

## Height-aware join

`join(left,right)` assumes every byte of left logically precedes every byte of right.

Algorithm:

```text
if either empty -> other
if height difference <= 1 -> branch(left,right)
if left much taller:
  left = Branch(a,b)
  joined = join(b,right)
  return rebalance(branch(a,joined))
if right much taller:
  right = Branch(a,b)
  joined = join(left,a)
  return rebalance(branch(joined,b))
```

This is the same conceptual spine-join pattern as persistent AVL concatenation.

## Leaf coalescing

Do not coalesce every adjacent pair during initial correctness implementation.

After correctness:

- choose target leaf bytes, e.g. 2048;
- if two adjacent Leaf strings together fit target, flatten just those two leaves into one String;
- never flatten whole subtrees merely to coalesce.

Coalescing policy belongs to Rope source and can be benchmarked independently.

## Byte slicing

`sliceNode(node,start,end)` receives canonical bounds relative to node.

Preconditions:

```text
0 <= start <= end <= node.byteCount
start/end are UTF-8 boundaries of logical rope text
```

Fast paths:

- `[0,node.bytes)` -> return same node;
- empty range -> None.

Branch with leftBytes:

```text
end <= leftBytes
  -> slice left
start >= leftBytes
  -> slice right(start-leftBytes,end-leftBytes)
crosses
  -> join(slice left(start,leftBytes), slice right(0,end-leftBytes))
```

Leaf:

- validate String boundary;
- full range -> same Leaf;
- partial range -> copy slice to fresh String, then Leaf.

## Boundary validation

A Rope-level `isCharBoundary(byteOffset)` descends to the leaf containing that boundary.

Special cases:

- 0 and byteCount are always boundaries;
- interior branch boundary between leaves is always a boundary because every leaf contains valid complete UTF-8 strings;
- interior leaf offset delegates to String.isCharBoundary.

Public edit/slice operations validate before constructing any new published root.

## Character indexing

Since subtree charCount is cached, future `charAt(index)` can descend by left.charCount.

Returning a byte-based StringIndex requires also accumulating byte prefix counts during descent.

Do not make character ordinal and byte offset interchangeable.

## Chunk iterator and materialization

[RopeChunkIter](../../source/universe/text/rope.telos) begins with the root
when present. On a branch it pushes right, then left. A leaf yields a
String. Empty pending storage marks permanent exhaustion. The stack uses
O(height) slots and visits each node once.

Empty ropes flatten to the empty string. A single leaf returns its own
String. A multi-leaf rope collects String references in a list matching
the existing `String.rawJoin` contract and joins once. No per-leaf display
conversion runs. Partial slices use `rawSlice` only after validating both
UTF-8 boundaries. Whole subtrees remain shared.

## RopeBuilder

The [builder](../../collections/rope.md) stores a List of Rope slots and
the total byte count. Empty slots use an empty Rope. Slot i represents
2^i consecutive nonempty appends, regardless of their starting heights.
An append joins older parts on the left. All joins happen before the
builder publishes a carry and clears the consumed slots. Empty appends
leave the builder unchanged.

To build, walk low slots to high and prepend each older occupied part.
This preserves encounter order for uneven segment counts. A build keeps
the builder intact. Clearing the builder never changes a saved root.
The [owner tests](../../source/tests/rope_checks.telos) check rotation,
cached metrics and persistence through repeated left and right joins.

## Text abstraction migration

### Current problem

`Text.asSubstring -> Substring` means every Text must be representable by one contiguous String view.

### Preferred change

Split capabilities:

```text
trait Text {
  type Chars
  type Bytes
  byteCount
  charCount
  isEmpty
  chars
  utf8
}

trait ContiguousText where Self |= Text {
  asSubstring -> Substring
}
```

`String` and `Substring` implement both. Rope implements Text only.

Then migrate APIs that truly require contiguous data to `ContiguousText`; streaming consumers should accept Text.

### TextCursor / LineMap

Current implementations force an asSubstring conversion.

Long-term choices:

1. generic cursor over `Text.Bytes/Chars` plus index protocol;
2. specialized Rope cursor and a higher-level cursor trait;
3. generalized `TextView` associated type.

Prefer capability split first; it is the smallest honest correction.

## StringBuilder interaction

Rope flattening benefits immediately from a real StringBuilder reserve implementation.

Recommended StringBuilder optimization is separate and should preserve:

```text
StringBuilder.toString -> String
```

Rope never changes that contract.

## Compiler assistance

Useful existing/general optimizations:

- final immutable property projection;
- product scalar replacement for temporary `(node,height)` style results;
- inlining `nodeHeight`, `byteCount`, branch accessors;
- escape analysis for short-lived iterator stack products;
- List builder scalarization;
- concatenation-chain lowering where source semantics permit.

Forbidden:

- Rope-specific opcodes;
- native AVL rotations;
- native Rope join/slice policy.

## Tests

### Deterministic

- empty/single leaf;
- repeated right append 100k chunks;
- repeated left prepend;
- alternating concat sizes;
- every slice boundary for short Unicode strings;
- multibyte scalars at leaf boundaries;
- insertion/removal/replacement around boundaries;
- flatten equality against String model;
- retained historical versions.

### Structural

Recursive validator checks:

```text
Leaf bytes/chars match String
Branch metrics equal child sums
Branch height is exact
abs(balance) <= 1
no empty nodes
```

### Property

Compare Rope edit traces with a contiguous String reference model.

## Benchmarks

- append N 16-byte chunks;
- concatenate equal-size trees;
- concatenate highly skewed sizes;
- random 1-KiB edits in 1/10/100-MiB logical text;
- 1% slice;
- full flatten;
- chunk iteration;
- retained-version memory.
