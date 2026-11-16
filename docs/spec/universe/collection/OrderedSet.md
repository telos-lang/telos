# `OrderedSet<T>`

`OrderedSet<T>` is a mutable set that contains unique members in encounter
order. `from<I>(_ source: I)` is strict: the first duplicate raises
`ArgumentError` and later input is not consumed. `add` is idempotent and
preserves the existing representative and position. Positional insertion is
strict and rejects an existing member.

| Selector | Contract |
|---|---|
| `new() -> Self` | Construct an empty ordered set. |
| `from<I>(_ source: I) -> Self` | Construct from unique members in source order. |
| `size -> Int` | Number of unique members. |
| `contains(_ value: T) -> Bool` | Whether a member is present. |
| `add(_ value: T) -> Self` | Append when absent; duplicate is a no-op. |
| `insert(_ value: T, at i: Int) -> Result<Unit, Error>` | Strict positional insertion; duplicate gives `ArgumentError`, invalid position gives `IndexError`. |
| `at(_ i: Int) -> Option<T>` | Member at a position, or `None`. |
| `indexOf(_ value: T) -> Option<Int>` | Position of a member, or `None`. |
| `replaceAt(_ i: Int, with value: T) -> Result<T, Error>` | Replace and return the prior value; a duplicate elsewhere gives `ArgumentError`; replacing with an equal member at the same slot is a no-op preserving the representative. |
| `move(_ from: Int, to i: Int) -> Result<Unit, Error>` | Move to final post-move position; same position is a no-op. |
| `remove(_ value: T) -> Self` | Remove a member if present; absence is a no-op. |
| `removeAt(_ i: Int) -> Result<T, Error>` | Remove and return the member at a position. |
| `clear -> Unit` | Remove all members. |
| `iter -> OrderedSetIter<T>` | Iterate in current positional order. |
| `==(_ other: Self) -> Bool` | Compare members position by position using key/member equivalence. |

Positional indices, including negative indices, use the same exact
normalization and valid ranges as [`IndexedDict`](IndexedDict.md). Insert at
`size` appends; move-to-size is invalid. Equality is order-sensitive. Existing
`Set` behavior remains unchanged and order-insensitive.

The shared hashing, callback, iteration, and equality rules are defined in
[`collection-families.md`](collection-families.md).

## Order is part of this set

Encounter order controls positional reads, moves, and equality for
OrderedSet. Adding an already-present member leaves both its representative
and position unchanged. A [`Set<T>`](Set.md) also keeps deterministic
insertion-order iteration, but its equality ignores that order and it offers
no positional edits. Use OrderedSet when the order itself must be inspected or
changed as part of the collection's value.
