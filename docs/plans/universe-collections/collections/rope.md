# Rope

## Role

`Rope` is a persistent UTF-8 text value optimized for large text, repeated concatenation, slicing, and edits where flattening a contiguous String on every change would be wasteful.

It belongs to `universe.text`, not `universe.collection`: its invariants are text-specific.

## Non-goals

- It is not a replacement for small ordinary `String` values.
- It is not a generic `Rope<T>` sequence in v1.
- It does not change String's contiguous representation.
- It does not introduce native rope policy.

## Primary workloads

- source buffers/editors;
- compiler/parser text assembled from many fragments;
- templating and generated source;
- log/message construction that outgrows StringBuilder chunk lists;
- persistent text edits retaining historical versions.

## Proposed public surface

```telos
export class Rope is Value {
  Self() -> Rope
  Self(_ text: String) -> Rope

  byteCount -> Int
  charCount -> Int
  isEmpty -> Bool

  concatenating(_ other: Rope) -> Rope
  appending(_ text: String) -> Rope
  prepending(_ text: String) -> Rope

  sliceBytes(_ start: Int, _ end: Int) -> Rope
  inserting(_ text: String, atByte offset: Int) -> Rope
  removingBytes(_ start: Int, _ end: Int) -> Rope
  replacingBytes(_ start: Int, _ end: Int, with text: String) -> Rope

  chunks -> RopeChunkIter
  toString -> String
}
```

Character-index editing should be added only after the index abstraction is settled. Byte offsets must always be UTF-8 scalar boundaries.

## Representation

Balanced immutable binary tree:

```text
RopeNode
  Leaf(text, bytes, chars)
  Branch(left, right, bytes, chars, height)
```

Cached subtree byte/character counts make navigation O(log n) once leaf metrics are known.

## Leaf policy

Initial target leaf size:

```text
1–4 KiB UTF-8 bytes
```

but this is tuning, not public semantics.

Construction from a String may retain that String directly as one leaf.

Slicing a leaf should create a fresh String for a retained rope fragment unless the slice is the entire leaf. Retaining a tiny Substring into a huge String can pin the huge source indefinitely.

That copy policy is especially important for editors.

## Balancing

Use AVL-style height balance first because:

- source implementation is straightforward;
- RangeMap already demonstrates AVL policy in Telos;
- concatenation can rebalance in O(log n);
- rotations preserve immutable sharing.

Do not introduce a native rope balancing primitive.

## Concatenation

`concatenating` joins roots structurally.

If one side is much taller, recurse down that side's inner spine and rebuild/rebalance only the path.

Complexity target:

```text
O(|height(left) - height(right)| + 1)
```

rather than flattening either side.

## Slicing

Recursive byte-range slicing:

- completely outside subtree -> empty;
- completely covers subtree -> return subtree unchanged;
- partial Leaf -> copy selected String bytes after boundary validation;
- partial Branch -> slice children and concatenate normalized results.

Historical versions share completely covered subtrees.

## Edits

Edits derive from split/slice + concat:

```text
insert = prefix + inserted + suffix
remove = prefix + suffix
replace = prefix + replacement + suffix
```

Later a dedicated split primitive can reduce traversal duplication if profiles justify it.

## Iteration

`RopeChunkIter` should traverse leaves using O(height) stack state and yield String chunks without flattening.

Character/byte iterators can then stream through chunks.

## Equality/hash

Do not define equality by tree shape.

Logical text equality compares UTF-8 content.

Hash should be content-based and independent of chunk boundaries/tree shape. A composable rolling/hash-tree strategy is attractive, but must match String's equality/hash law if Rope and String are intended to compare cross-type.

Cross-type String/Rope equality is deferred until Text equality semantics are explicit.

## Text-trait problem

The current Text trait requires a non-allocating `asSubstring -> Substring`, and Substring can only view one contiguous String.

Rope therefore **must not implement current Text in v1**.

Preferred compatibility migration:

1. introduce a generalized text-view capability or revise Text;
2. migrate TextCursor/LineMap away from requiring one Substring;
3. add Rope's streaming chars/utf8 implementation;
4. only then declare `impl Text for Rope`.

See the implementation spec for concrete options.

## Builder relationship

`StringBuilder` and Rope have different goals:

- StringBuilder: mutable one-shot construction ending in a contiguous String;
- RopeBuilder: mutable one-shot construction ending in persistent non-contiguous Rope;
- Rope: persistent editing/concatenation.

A StringBuilder should not silently become Rope because `toString` promises String.

## VM/language assistance

Initial Rope should require **zero new primitives**.

Reusable assistance:

- final getter projection for RopeNode data;
- scalar replacement of rotation/split result products;
- List stack iterator inlining;
- String raw slice/finalization already available;
- generic concatenation-chain rewrite to StringBuilder/RopeBuilder where semantics permit.

Potential later storage assistance must be generic immutable dense bytes/chunks, not Rope-native tree policy.

## Success criteria

- append/concat avoids quadratic copying;
- substring edits share unaffected subtrees;
- UTF-8 boundaries are never broken;
- no hidden flattening in ordinary reads/navigation;
- full flatten is one explicit O(n) allocation;
- tree remains logarithmically balanced under adversarial concatenation.
