# WIP — persistent and mutable keyed collections

**Targets:**

- `packages/universe/src/collection/map.telos`
- `packages/universe/src/collection/mutable_map.telos`
- `packages/universe/src/collection/set.telos`
- `packages/universe/src/collection/mutable_set.telos`
- `packages/universe/src/traits.telos` (`Collect` only where useful)

**Status:** first production-shaped draft

## Shared keyed-collection model

All four keyed collection families use the canonical key semantics supplied by the element/key type's [`Hash`] capability.

```text
Map<K,V> / Set<T>
  immutable persistent Value collections

MutMap<K,V> / MutSet<T>
  mutable identity-bearing Object peers

key lookup / duplicate detection
  canonical key equivalence from Hash evidence
  not ordinary == and not ===
```

Encounter order and extensional equality are separate concepts:

- iteration/rendering use deterministic first-insertion encounter order;
- `Map`/`Set` equality ignores encounter order;
- the first stored representative of a key-equivalence class is preserved until removal;
- persistent updates return a collection value and leave the receiver valid;
- mutable peers update one identity-bearing object in place.

---

## `Map<K, V>`

### Module comment

````telos
//! Immutable persistent hash maps.
//!
//! [`Map<K, V>`] stores one association per canonical key-equivalence class and
//! preserves deterministic first-insertion encounter order for traversal.
````

### Declaration comment

````telos
/// An immutable persistent mapping from hashable keys to values.
///
/// `Map<K, V>` stores one association for each canonical key-equivalence
/// class defined by `K`'s [`Hash`] capability. Lookup and duplicate detection
/// use that key relation rather than ordinary `==`.
///
/// Updates are persistent: `setting` and `removing` return map values without
/// mutating the receiver. Existing map values remain valid.
///
/// Encounter order is the first-insertion order of distinct key classes.
/// Replacing a value through an equivalent key preserves the original stored
/// key representative and its encounter position.
///
/// Map equality, when available, is extensional: encounter order and the exact
/// representative retained for an equivalent key class do not participate.
///
/// ## When to use
///
/// Use `Map` when callers should observe immutable [`Value`] semantics and
/// persistent updates. Use [`MutMap`] when one identity-bearing map should be
/// updated in place.
///
/// @typeparam K — Key type with canonical key-equivalence/hash evidence.
/// @typeparam V — Mapped value type.
export native class Map<K |= Hash, V> is Value {
  ...
}
````

### `size` / `get`

````telos
/// Number of distinct key-equivalence classes stored in this map.
native size -> Int

/// Returns the mapped value for the key-equivalence class containing `query`.
///
/// Values outside `K`'s canonical key domain simply miss.
///
/// @returns The mapped value, or `None` when no equivalent key is present.
native get(_ query: Any) -> Option<V>
````

### `setting` / `removing`

````telos
/// Returns a map with `value` associated with `key`.
///
/// When an equivalent key is already present, the original stored key
/// representative and encounter position are preserved and only the mapped
/// value changes.
native setting(_ value: V, for key: K) -> Map<K, V>

/// Returns a map without the key-equivalence class containing `key`.
///
/// When no equivalent key is present, the result may be the receiver itself.
native removing(_ key: K) -> Map<K, V>
````

### Traversal

````telos
/// Returns a fresh traversal of entries in encounter order.
entries -> MapIter<K, V>

/// Returns a fresh traversal of keys in encounter order.
keys -> MapKeysIter<K, V>

/// Returns a fresh traversal of mapped values in encounter order.
values -> MapValuesIter<K, V>
````

### Equality and hash

````telos
/// Tests extensional equality with another `Map<K, V>`.
///
/// Keys match through canonical key equivalence. Mapped values compare through
/// `V`'s [`Eq`] relation. Encounter order and stored key representatives do
/// not participate.
==(_ other: Any) -> Bool
````

This comment belongs under `impl<K |= Hash, V |= Eq> Eq for Map<K, V>` rather than the base type.

Conditional hash:

````telos
/// Returns an order-independent hash of this map's extensional key/value
/// content.
///
/// Available only when mapped values provide [`Hash`] evidence.
native hash -> Int
  where V |= Hash
````

Do not describe internal persistent roots, cached key hashes, or order-index structures in public entry-point docs.

---

## `MutMap<K, V>`

### Module comment

````telos
//! Mutable insertion-ordered hash maps.
//!
//! [`MutMap<K, V>`] is the identity-bearing mutable peer of [`Map<K, V>`].
````

### Declaration comment

````telos
/// A mutable, insertion-ordered mapping from hashable keys to values.
///
/// `MutMap` uses the same canonical key-equivalence rules as [`Map`] but
/// updates one identity-bearing [`Object`] in place.
///
/// Inserting through an equivalent key preserves the first stored key
/// representative and encounter position while replacing the mapped value.
/// Removing that key class and later inserting an equivalent key creates a new
/// representative at the end of encounter order.
///
/// ## Iteration and mutation
///
/// Active iterators are fail-fast for structural changes to the observable
/// entry sequence. Such a change raises an `Error` with kind
/// `#concurrentMutation`. Once an iterator has reported exhaustion, later
/// mutation does not revive it.
///
/// ## Persistent conversion
///
/// `freeze` returns an immutable persistent [`Map`] with the same key
/// representatives, mapped values, and encounter order.
///
/// @typeparam K — Key type with canonical key-equivalence/hash evidence.
/// @typeparam V — Mapped value type.
export native class MutMap<K |= Hash, V> is Object {
  ...
}
````

### Mutation

````telos
/// Associates `value` with `key` in place.
///
/// @returns The previously mapped value, or `None` when a new key-equivalence
/// class was inserted.
native insert(_ value: V, for key: K) -> Option<V>

/// Removes the association for the key-equivalence class containing `key`.
///
/// @returns The removed mapped value, or `None` when the key class was absent.
native remove(_ key: K) -> Option<V>

/// Removes every association.
native clear -> Unit
````

### Copy/conversion

````telos
/// Returns an independent mutable copy with the same associations and
/// encounter order.
native clone -> MutMap<K, V>

/// Returns an immutable persistent map with the same associations and
/// encounter order.
native freeze -> Map<K, V>
````

### Equality

````telos
/// Tests extensional equality with another `MutMap<K, V>`.
///
/// Allocation identity and encounter order do not participate. Keys use
/// canonical key equivalence; mapped values use `V`'s [`Eq`] relation.
==(_ other: Any) -> Bool
````

Mutable maps intentionally do not become lawful `Hash` keys merely because their contents can be compared.

---

## `Set<T>`

### Module comment

````telos
//! Immutable persistent sets with canonical key semantics.
//!
//! [`Set<T>`] stores one representative per key-equivalence class and
//! preserves deterministic first-insertion encounter order for traversal.
````

### Declaration comment

````telos
/// An immutable persistent set of hashable values.
///
/// `Set<T>` stores one representative from each canonical key-equivalence
/// class defined by `T`'s [`Hash`] capability. Membership and duplicate
/// detection use that relation rather than ordinary `==`.
///
/// `adding` and `removing` return new set values without mutating the receiver.
/// Adding a value equivalent to an existing member preserves the existing
/// representative and encounter position.
///
/// Encounter order is first-insertion order, but set equality and hashing are
/// extensional and independent of encounter order.
///
/// ## When to use
///
/// Use `Set` for persistent immutable membership values. Use [`MutSet`] when
/// one identity-bearing set should be updated in place.
///
/// @typeparam T — Member type with canonical key-equivalence/hash evidence.
export native class Set<T |= Hash> is Value {
  ...
}
````

### Core members

````telos
/// Number of distinct key-equivalence classes stored in this set.
native size -> Int

/// Returns the stored representative equivalent to `query`.
///
/// Values outside `T`'s key domain simply miss.
native get(_ query: Any) -> Option<T>

/// Returns a set containing `value`.
///
/// If an equivalent member is already present, its existing representative
/// and encounter position are preserved.
native adding(_ value: T) -> Set<T>

/// Returns a set without the member equivalent to `value`.
native removing(_ value: T) -> Set<T>
````

### Set equality/hash

````telos
/// Tests extensional set equality.
///
/// Encounter order and the exact representative retained for each
/// key-equivalence class do not participate.
==(_ other: Any) -> Bool

/// Returns an order-independent hash of this set's extensional membership.
native hash -> Int
````

`Set<T>` already requires `T |= Hash`, so the member hash can be documented as part of Set's own stable key semantics. The broader project still needs to ensure this inherent member corresponds to actual `impl Hash for Set<T>` if the type should itself satisfy generic `Hash` bounds.

### Set algebra

Set algebra comments should focus on representative/order behavior where surprising:

````telos
/// Returns the union of this set and `other`.
///
/// Existing representatives/order come from this set; previously absent
/// members from `other` are appended in `other`'s encounter order.
union(_ other: Set<T>) -> Set<T>

/// Returns members present in both sets, preserving this set's representatives
/// and encounter order.
intersection(_ other: Set<T>) -> Set<T>
````

---

## `MutSet<T>`

### Module comment

````telos
//! Mutable insertion-ordered sets with canonical key semantics.
//!
//! [`MutSet<T>`] is the identity-bearing mutable peer of [`Set<T>`].
````

### Declaration comment

````telos
/// A mutable, insertion-ordered set of hashable values.
///
/// `MutSet` uses the same canonical key-equivalence rules as [`Set`] while
/// maintaining identity-bearing mutable state.
///
/// Inserting an equivalent member is a semantic no-op that preserves the
/// existing representative and encounter position. Removing a member and
/// later inserting an equivalent value places the new representative at the
/// end.
///
/// Active iterators are fail-fast for structural membership/order changes,
/// raising an `Error` with kind `#concurrentMutation`. Once an iterator
/// reports exhaustion, later mutation does not revive it.
///
/// `freeze` returns an immutable persistent [`Set`] preserving representatives
/// and encounter order.
///
/// @typeparam T — Member type with canonical key-equivalence/hash evidence.
export native class MutSet<T |= Hash> is Object {
  ...
}
````

### Mutation

````telos
/// Inserts `value` when its key-equivalence class is absent.
///
/// @returns `true` when membership changed; `false` when an equivalent member
/// was already present.
native insert(_ value: T) -> Bool

/// Removes the member equivalent to `value`.
///
/// @returns `true` when membership changed; `false` when no equivalent member
/// was present.
native remove(_ value: T) -> Bool

/// Removes every member.
native clear -> Unit
````

### Copy/conversion

````telos
/// Returns an independent mutable copy with the same members and encounter
/// order.
native clone -> MutSet<T>

/// Returns an immutable persistent set with the same representatives and
/// encounter order.
native freeze -> Set<T>
````

### Equality

````telos
/// Tests extensional set equality.
///
/// Allocation identity and encounter order do not participate; membership is
/// compared through canonical key equivalence.
==(_ other: Any) -> Bool
````

## `Collect` interaction

Collection construction docs should state duplicate behavior rather than re-explain `Collect`:

```text
Map.collect
  first key representative fixes encounter position
  last mapped value for the key class wins

Set.collect
  first member representative fixes encounter position

MutMap/MutSet.collect
  same key/member rules into fresh mutable identity-bearing containers
```

## Keyed collection documentation rules

- Always say **canonical key equivalence**, never imply ordinary `==` performs keyed lookup.
- Keep encounter order separate from extensional equality/hash.
- Distinguish persistent `Value` updates from mutable `Object` updates.
- State fail-fast behavior only for mutable keyed iterators where it is actually implemented.
- Do not expose hash-trie nodes, order-index roots, cached key hashes, mutation-version counters, callback-free bridge functions, or storage snapshots in public entry-point docs.
- `freeze` preserves key semantics; it changes mutability/identity category, not what counts as the same key.

## Review flags

- `CHECK-MAP-HASH-EVIDENCE`: verify `Map<K,V>` conditionally satisfies `Hash` when `V |= Hash`, not merely exposes a member named `hash`.
- `CHECK-SET-HASH-EVIDENCE`: verify whether `Set<T>` itself has/derives `Hash` conformance in addition to the inherent `hash` member.
- `CHECK-EXACT-SAME`: persistent Map/Set `===` includes encounter order/representatives per the value-kernel model even though `==`/hash are extensional; consider a dedicated advanced note if users commonly need that distinction.
- `CONCURRENT-MUTATION-RESOLVED`: this is a catchable runtime `Error` classified by `kind == #concurrentMutation`, not a dedicated public error class; document it in prose rather than inventing `@raises ConcurrentMutation`.
- `CHECK-FREEZE-COST`: do not promise O(1) or structural sharing unless intentionally ratified as API.
- `CHECK-QUERY-ANY`: keep `get(Any)` explanation aligned with key-domain membership semantics; values outside the key domain must miss rather than raise.
- `NO-MUTATION-VERSION`: mutation counters are implementation machinery; document fail-fast consequences only.