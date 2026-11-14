# `Buffer<T>`

`Buffer<T>` is a bounded mutable sequence used to build collection values.
Construction fixes a nonnegative capacity and starts with an empty initialized
prefix. `size` is the current prefix length; `capacity` is the maximum length.
Uninitialized capacity is never readable as an element.

## Operations

- `at(index)` reads an initialized element. `get(index)` returns `None` for an
  absent index and accepts negative indices relative to the end.
- `set(index, value)` replaces an initialized element; it does not change
  `size`.
- `push(value)` appends one element and returns `Ok(())`. At capacity it
  returns `Error` and leaves the buffer unchanged. The buffer does not grow
  implicitly.
- `iter` returns a fresh traversal in increasing index order. Each `next`
  observes the buffer's current initialized prefix.
- `slice(range)` returns a read-only [`Slice<T>`](Slice.md) view.
- `toList` returns an independent List copy. Equality compares the initialized
  elements in order and does not include spare capacity.

Because Buffer is mutable, it cannot be used as a `Map` key or `Set` member.
The source contract does not prescribe how capacity is reserved or stored.
