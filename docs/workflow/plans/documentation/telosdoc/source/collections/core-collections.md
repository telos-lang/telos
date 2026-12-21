# Planned Telosdoc — core collections

The first collection documentation pass should make collection **selection** obvious: mutable vs persistent, dynamic vs fixed size, runtime vs static dimension, sequence vs keyed collection. It should not expose storage trees, mutation counters, callback-free bridges, or other implementation mechanics.

## `List<T>`

````telos
/// A mutable, growable ordered sequence of `T` values.
///
/// `List<T>` supports zero-based indexed access and in-place structural
/// mutation such as appending, replacing, and removing elements. Iteration
/// follows element order.
///
/// ## When to use
///
/// Use `List` as the default mutable sequence when its size changes over time.
/// Use [`Array`] when the element count is fixed after construction, and
/// [`Vector`] when the dimension should be part of the static type and the
/// sequence should have value semantics.
///
/// `List` is an [`Object`]: two lists have independent identity even when
/// their elements compare equal.
///
/// ## Complexity
///
/// Indexed access is constant time. Appending is amortized constant time.
///
/// @typeparam T — Element type.
native class List<T> is Object { ... }
````

High-value members:

````telos
/// Returns a fresh iterator over the list's current sequence.
iter -> ListIter<T>

/// Returns the element at zero-based index `i`.
///
/// @raises IndexError — When `i` is outside `0..<size`.
at(_ i: Int) -> T

/// Returns an element by index, accepting negative indices from the end.
///
/// @returns The matching element, or `None` when the normalized index is out
/// of range.
get(_ index: Int) -> Option<T>

/// Appends `value` to the end of this list.
append(_ value: T) -> Unit
````

## `Array<T>`

````telos
/// A mutable indexed sequence whose element count is fixed.
///
/// Array elements can be replaced in place, but the array does not grow or
/// shrink. Indexing is zero-based and iteration follows index order.
///
/// ## When to use
///
/// Use `Array` when code needs mutable indexed storage with a stable runtime
/// length. Use [`List`] when the sequence must grow or shrink, and [`Vector`]
/// when the exact dimension should be part of the type and mutation is not
/// required.
///
/// @typeparam T — Element type.
native class Array<T> is Object { ... }
````

## `Vector<T, N>`

````telos
/// An immutable homogeneous sequence with exactly `N` elements.
///
/// The dimension `N` is part of the vector's type, so APIs can require an
/// exact element count statically rather than checking the length only at
/// runtime.
///
/// `Vector` has value semantics: its identity is determined by its exact type
/// and elements rather than by a particular allocation.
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
export native class Vector<T, N: Int> is Value { ... }
````

## `Buffer<T>`

````telos
/// Bounded mutable storage for incrementally constructing a sequence.
///
/// A buffer has a fixed capacity and a current initialized prefix. `push`
/// appends while capacity remains and reports exhaustion as a recoverable
/// error.
///
/// ## When to use
///
/// Use `Buffer` for bounded construction when a maximum size is known and
/// exceeding it should be handled explicitly. Use [`List`] when growth should
/// occur automatically.
///
/// Iteration observes the initialized prefix and is live until it reaches
/// exhaustion; once exhausted, the iterator remains exhausted.
///
/// @typeparam T — Element type.
native class Buffer<T> is Object { ... }
````

## `Map<K, V>`

````telos
/// An immutable persistent mapping from hashable keys to values.
///
/// `Map<K, V>` stores one association for each key-equivalence class defined
/// by `K`'s [`Hash`] contract. Lookup and duplicate-key handling therefore use
/// key equivalence rather than ordinary `==` alone.
///
/// Updates are persistent: `setting` and `removing` return a map value without
/// mutating the receiver. Existing maps remain valid.
///
/// Encounter order is the first-insertion order of distinct key classes.
/// Replacing a value for an equivalent key preserves the original stored key
/// representative and its encounter position.
///
/// ## When to use
///
/// Use `Map` when callers should observe immutable value semantics and
/// persistent updates. Use [`MutMap`] when an identity-bearing map should be
/// updated in place.
///
/// @typeparam K — Hashable key type.
/// @typeparam V — Mapped value type.
export native class Map<K |= Hash, V> is Value { ... }
````

High-value members:

````telos
/// Returns the mapped value for the key-equivalence class containing `query`.
///
/// Values outside the key domain simply miss.
native get(_ query: Any) -> Option<V>

/// Returns a map with `value` associated with `key`.
///
/// Replacing an existing equivalent key preserves its stored representative
/// and encounter position.
native setting(_ value: V, for key: K) -> Map<K, V>

/// Returns a map without the key-equivalence class containing `key`.
native removing(_ key: K) -> Map<K, V>
````

## `MutMap<K, V>`

````telos
/// A mutable, insertion-ordered mapping from hashable keys to values.
///
/// `MutMap` uses the same key-equivalence rules as [`Map`] but updates one
/// identity-bearing map object in place.
///
/// Inserting an equivalent key preserves the first stored key representative
/// and its encounter position while replacing the mapped value.
///
/// Active iterators are fail-fast for structural mutation. Once an iterator
/// is exhausted, it remains exhausted and no longer observes later mutation.
///
/// Use `freeze` to obtain an immutable persistent [`Map`] with the same
/// associations and encounter order.
///
/// @typeparam K — Hashable key type.
/// @typeparam V — Mapped value type.
export native class MutMap<K |= Hash, V> is Object { ... }
````

## `Set<T>`

````telos
/// An immutable persistent set of hashable values.
///
/// `Set<T>` stores one representative from each key-equivalence class defined
/// by `T`'s [`Hash`] contract. Membership and duplicate detection use that key
/// equivalence.
///
/// `adding` and `removing` return new set values without mutating the receiver.
/// Adding an equivalent member preserves the existing representative and
/// encounter position.
///
/// Encounter order is first-insertion order, but set equality and hashing are
/// independent of that order.
///
/// Use [`MutSet`] when membership should be updated in place.
///
/// @typeparam T — Hashable member type.
export native class Set<T |= Hash> is Value { ... }
````

## `MutSet<T>`

````telos
/// A mutable, insertion-ordered set of hashable values.
///
/// `MutSet` uses the same key-equivalence rules as [`Set`] while maintaining
/// identity-bearing mutable state.
///
/// Inserting an equivalent member is a no-op that preserves the existing
/// representative and encounter position. Removing and later reinserting the
/// same key class places the new representative at the end.
///
/// Active iterators are fail-fast for structural mutation. Use `freeze` to
/// obtain an immutable persistent [`Set`].
///
/// @typeparam T — Hashable member type.
export native class MutSet<T |= Hash> is Object { ... }
````

## Collection-selection summary

```text
grow/shrink + mutable identity       -> List<T>
fixed runtime size + mutable         -> Array<T>
fixed static dimension + immutable  -> Vector<T, N>
bounded construction                -> Buffer<T>
persistent keyed value              -> Map<K,V> / Set<T>
mutable keyed identity              -> MutMap<K,V> / MutSet<T>
```

## Editorial rules for collections

- Put the **selection rule** near the top; developers commonly arrive at collection docs while choosing a representation.
- State mutability, identity/value semantics, ordering, and persistence explicitly.
- Document iterator mutation behavior when it affects correctness.
- Do not expose hash-trie nodes, storage roots, mutation-version counters, callback-free native bridges, or cache layout in public type comments.
- Preserve the key distinction between ordinary `==` and key equivalence supplied by `Hash` where Map/Set semantics depend on it.
- Complexity statements are contracts. Keep only the ones intentionally guaranteed by the API.
- Do not mechanically document every conversion or convenience method; focus detailed member docs on behavior that differs from ordinary expectations.