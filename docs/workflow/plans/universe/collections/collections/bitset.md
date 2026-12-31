# BitSet and MutBitSet

[Source](../source/universe/collection/bitset.telos) uses 63 nonnegative
payload bits per Int. The BitWords protocol describes this packing for mixed operations. Members are
nonnegative integers. Negative membership and update arguments raise
`ArgumentError`. For traversal, `nextSetBit(after: -1)` starts at zero.

Both peers expose O(1) `size` and `count`, `isEmpty`, `contains`, `first`, `last`, strict
successor `nextSetBit(after:)`, ascending `iter` and `collect`. No successor
returns `None`. `adding` and `removing` keep the original value on a no-op.
`insert` and `remove` report a membership change. `clear` empties the builder.

`union`, `intersection`, `difference` and `symmetricDifference` accept either
peer and produce a BitSet. `isSubset(of:)` and `isDisjoint(with:)` can stop
at the first counterexample. Every nonempty result ends in a nonzero word.
A writable cursor freezes once on creation. Later edits cannot change it.

A membership probe reads at most one word. Writable growth fills any gap.
Algebra scans the relevant word range and counts output bits with
`Int.bitCount`. Iteration uses `trailingZeros` and clears the lowest set
bit. `last` reads the final word's `bitLength`. Sparse high indices can
require much more memory than `Set<Int>`. Check word boundaries 62/63,
empty words, normalized tails and mixed operands against a set model.
