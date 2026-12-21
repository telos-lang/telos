# WIP — core indexed/bounded sequence choices

**Targets:**

- `packages/universe/src/collection/list.telos`
- `packages/universe/src/collection/array.telos`
- `packages/universe/src/collection/vector.telos`
- `packages/universe/src/collection/buffer.telos`

**Status:** first production-shaped draft

## Selection model

The type comments should make this choice obvious before describing methods:

```text
List<T>
  mutable identity + grow/shrink

Array<T>
  mutable identity + fixed runtime length

Vector<T,N>
  immutable value + exact static dimension N

Buffer<T>
  mutable identity + bounded incremental construction
```

---

## `List<T>`

### Module comment

````telos
//! Mutable growable indexed sequences.
//!
//! [`List<T>`] is the default general-purpose sequence when elements are
//! ordered, indexed, and the sequence may grow or shrink over time.
````

### Declaration comment

````telos
/// A mutable, growable ordered sequence of `T` values.
///
/// `List<T>` supports zero-based indexed access and in-place structural
/// mutation such as appending, inserting, replacing, and removing elements.
/// Iteration follows sequence order.
///
/// `List` is an [`Object`]: each list has identity independently of the values
/// it currently contains.
///
/// ## When to use
///
/// Use `List` as the default mutable sequence when the number of elements may
/// change. Use [`Array`] when the runtime length should remain fixed,
/// [`Vector`] when the exact dimension belongs in the static type and the
/// sequence should have value semantics, and [`Buffer`] for bounded
/// incremental construction.
///
/// ## Complexity
///
/// Indexed access is constant time. Appending is amortized constant time.
///
/// @typeparam T — Element type.
native class List<T> is Object {
  ...
}
````

Complexity wording is retained because the current module already presents it as an API-level property.

### `withCapacity`

````telos
/// Creates an empty list with capacity reserved for at least `capacity`
/// elements.
///
/// Reserving capacity does not change the list's logical size.
///
/// @raises ArgumentError — When `capacity` is negative.
Self.withCapacity(_ capacity: Int) -> List<T>
````

### `size`, `first`, `last`

````telos
/// Number of elements currently in the list.
size -> Int

/// First element, or `None` when the list is empty.
first -> Option<T>

/// Last element, or `None` when the list is empty.
last -> Option<T>
````

### Index access

````telos
/// Returns the element at canonical zero-based index `i`.
///
/// Negative indices are not accepted by `at`; use `get` for optional
/// end-relative lookup.
///
/// @raises IndexError — When `i` is outside `0..<size`.
at(_ i: Int) -> T

/// Returns the element at `index`, accepting negative indices from the end.
///
/// @returns The element when the normalized index is in range; otherwise
/// `None`.
get(_ index: Int) -> Option<T>
````

### Mutation

````telos
/// Appends `value` to the end of this list.
append(_ value: T) -> Unit

/// Inserts `value` at `index`.
///
/// Negative indices are normalized relative to the current end.
///
/// @returns `Ok(())` on success or `IndexError` when the normalized insertion
/// position is out of range.
insert(_ value: T, at index: Int) -> Result<Unit, Error>
````

### Iteration

````telos
/// Returns a fresh iterator over this list.
///
/// The iterator reads the live list as it advances. Growth or element changes
/// that occur before exhaustion may therefore affect later items observed by
/// the iterator.
iter -> ListIter<T>
````

### BLOCK-D2 — List iterator mutation contract is implicit

`ListIter` reads `_values.size` on every `next` and has no mutation-version guard. This means it appears intentionally live rather than snapshot/fail-fast. Production docs should confirm whether structural mutation during iteration is a supported contract or merely current implementation behavior before promising it publicly.

---

## `Array<T>`

### Module comment

````telos
//! Mutable indexed sequences with fixed runtime length.
````

### Declaration comment

````telos
/// A mutable indexed sequence whose element count is fixed.
///
/// Array elements can be replaced in place, but the array does not grow or
/// shrink. Indexing is zero-based and iteration follows index order.
///
/// `Array` is an identity-bearing [`Object`].
///
/// ## When to use
///
/// Use `Array` when code needs mutable indexed storage with a stable runtime
/// length. Use [`List`] when the sequence must grow or shrink, and [`Vector`]
/// when the exact dimension should be part of the type and mutation is not
/// required.
///
/// @typeparam T — Element type.
native class Array<T> is Object {
  ...
}
````

### Access/mutation

````telos
/// Returns the element at canonical zero-based index `i`.
///
/// @raises IndexError — When `i` is outside `0..<size`.
at(_ i: Int) -> T

/// Returns the element at `index`, accepting negative indices from the end.
///
/// @returns The element when present; otherwise `None`.
get(_ index: Int) -> Option<T>

/// Replaces the element at zero-based index `i` and returns this array.
///
/// @raises IndexError — When `i` is outside `0..<size`.
at(_ i: Int, put: T) -> Array<T>
````

### Iteration

An `ArrayIter` holds the array and reads elements by index as it advances. Array length is fixed, but element replacements may be visible before the corresponding index is read. Document that only if this live-value observation is intended to be a stable contract.

---

## `Vector<T, N>`

### Module comment

````telos
//! Immutable homogeneous sequences with a static dimension.
````

### Declaration comment

````telos
/// An immutable homogeneous sequence with exactly `N` elements.
///
/// The dimension `N` is part of the vector's type, so APIs can require an
/// exact element count statically rather than checking length only at runtime.
///
/// `Vector` has [`Value`] semantics: exact sameness is determined by its
/// applied type and element values rather than by a particular allocation.
///
/// ## When to use
///
/// Use `Vector<T, N>` for fixed-dimension values such as coordinates,
/// statically sized algorithm inputs, and APIs where dimension mismatch
/// should be a type error. Use [`Array`] for mutable fixed-length runtime
/// storage.
///
/// @typeparam T — Element type.
/// @typeparam N — Exact element count.
export native class Vector<T, N: Int> is Value {
  ...
}
````

### Access

````telos
/// Returns the element at `index`, accepting negative indices from the end.
///
/// @returns The element when present; otherwise `None`.
at(_ index: Int) -> Option<T>

/// Returns the element at `index`, accepting negative indices from the end.
///
/// @raises IndexError — When the normalized index is out of range.
[_ index: Int] -> T
````

### Hash note

`Vector.hash` is currently an inherent member. Do not state unconditional `Hash` conformance until the same conditional hashability issue tracked in BLOCK-B1 is resolved for element type `T`.

---

## `Buffer<T>`

### Module comment

````telos
//! Bounded mutable storage for incremental sequence construction.
````

### Declaration comment

````telos
/// Bounded mutable storage for incrementally constructing a sequence.
///
/// A buffer has a fixed capacity and a current initialized prefix. `push`
/// appends while capacity remains and reports exhaustion as a recoverable
/// error.
///
/// ## When to use
///
/// Use `Buffer` when a maximum element count is known and exceeding it should
/// be handled explicitly. Use [`List`] when capacity should grow
/// automatically.
///
/// @typeparam T — Element type.
native class Buffer<T> is Object {
  ...
}
````

### Capacity / push

````telos
/// Maximum number of elements this buffer can hold.
capacity -> Int

/// Appends `value` when capacity remains.
///
/// @returns `Ok(())` when appended or `Error` when the buffer is full.
push(_ value: T) -> Result<Unit, Error>
````

### Iteration

````telos
/// Returns a live iterator over the initialized prefix.
///
/// Before exhaustion, each `next` observes the buffer's current initialized
/// length, so values appended in time may become visible. Once the iterator
/// has returned `None`, it remains exhausted.
iter -> BufferIter<T>
````

This live-before-exhaustion behavior is explicit in current source comments and is appropriate to retain if it is intended API.

## Sequence documentation rules

- Put the representation-choice rule near the top.
- State `Object` versus `Value` semantics explicitly.
- Keep `at` versus `get` failure/negative-index behavior precise; current types are not perfectly uniform.
- Do not claim all sequence iterators share one mutation policy. `Buffer` is explicitly live; mutable keyed collections are fail-fast; List/Array need separate confirmation.
- Do not expose backing-storage budget, contiguous allocation, raw storage layout, or capacity-growth implementation unless intentionally guaranteed.
- Complexity claims are public promises; retain only those already intended at API level.

## Review flags

- `BLOCK-D2`: the List spec guarantees a fresh iterator and delegates base laws to Iter/Iterate, but does not ratify mutation visibility; do not promise the current live-under-mutation implementation behavior.
- `CHECK-ARRAY-ITER`: decide whether element replacement during Array iteration is intentionally observable.
- `CHECK-ARRAY-CAPACITY-WORDING`: source module says fixed-capacity; type semantics are more naturally “fixed length.” Confirm whether spare capacity exists or is observable.
- `CHECK-VECTOR-HASH`: reconcile element-hash requirements with inherent `Vector.hash`.
- `CHECK-BUFFER-AT`: `Buffer.at` delegates directly to raw access with no source-level bounds check; verify public out-of-range behavior before documenting it.
- `CHECK-SLICE`: range/slice semantics belong to a later P3 pass; keep top-level collection docs independent of detailed slice policy.