# `Slice<T>`

`Slice<T>` is a read-only view over a fixed contiguous range of an
`Array<T>`, `Vector<T, N>`, `Buffer<T>`, or another `Slice<T>`. Creating a
slice does not copy its elements. The view retains its backing collection for
its lifetime, and slicing an existing Slice keeps the same underlying range
owner.

## Operations

- `size` is the number of elements in the view and does not change during its
  lifetime.
- Indexed reads are limited to the view. `get(index)` returns `None` for an
  absent index and accepts negative indices relative to the end.
- `slice(range)` returns another read-only view over a subrange.
- `iter` returns a fresh traversal in increasing index order.
- `toList` returns an independent List copy. Equality is structural and
  order-sensitive.

Changes to a mutable backing Array or Buffer are visible through the Slice at
positions in its fixed range. A Vector backing is immutable. A Slice cannot be
used as a `Map` key or `Set` member, even when its current owner is immutable.

Range-bound interpretation is owned by the [`Range` slicing contract](Range.md).
A Slice does not expose element assignment or resize operations.

## View lifetime and copying

A Slice fixes a range and retains its backing collection, so its size and
selected positions remain fixed. The values at those positions may still
change when the owner is a mutable Array or Buffer. `toList` is the explicit
copying path when an independent, resizable sequence is needed. In contrast,
a List range read already creates a fresh List, and Bytes slicing returns an
independent byte copy.
