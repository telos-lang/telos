# `IndexedDict<K,V>`

`IndexedDict<K,V>` is a mutable ordered mapping. Key operations and positional
operations are separate: integer keys remain keys when `K` is `Int`. Replacing
an existing key preserves its position and stored key representative;
removing and later reinserting a key appends it unless positional insertion is
requested.

`from<I>(_ source: I)` consumes labeled `(key: K, value: V)` entries in source
order and raises `DuplicateKeyError` at the first duplicate without requesting
later entries.

| Selector | Contract |
|---|---|
| `new() -> Self` | Construct an empty dictionary. |
| `from<I>(_ source: I) -> Self` | Construct from unique labeled entries in source order. |
| `size -> Int` | Number of entries. |
| `get(_ key: K) -> Option<V>` | Value for a key, or `None`. |
| `[_ key: K] -> V` | Strict keyed lookup; missing key raises `KeyError`. |
| `contains(_ key: K) -> Bool` | Whether a key is present. |
| `insert(_ value: V, for key: K) -> Option<V>` | Append a new key and return `None`, or replace its value in place and return `Some(previousValue)`. |
| `insert(_ entry: (key: K, value: V), at i: Int) -> Result<Unit, Error>` | Strictly insert a new key at a position; duplicate gives `DuplicateKeyError`, invalid position gives `IndexError`. |
| `entryAt(_ i: Int) -> Option<(key: K, value: V)>` | Entry at a position, or `None`. |
| `keyAt(_ i: Int) -> Option<K>` | Key at a position, or `None`. |
| `valueAt(_ i: Int) -> Option<V>` | Value at a position, or `None`. |
| `indexOfKey(_ key: K) -> Option<Int>` | Position of a key, or `None`. |
| `move(_ from: Int, to i: Int) -> Result<Unit, Error>` | Move an entry to final post-move position `i`; same position is a no-op. |
| `removeAt(_ i: Int) -> Result<(key: K, value: V), Error>` | Remove and return the entry at a position. |
| `remove(_ key: K) -> Self` | Remove the key if present; absence is a no-op. |
| `clear -> Unit` | Remove all entries. |
| `iter -> IndexedDictIter<K,V>` | Iterate labeled entries in current positional order. |
| `==(_ other: Self) -> Bool` | Compare ordered entry sequences; key positions use key equivalence and values use Telos equality. |

For a collection of length `n`, a negative positional index `i` normalizes to
`n+i`, using exact integer arithmetic. Reads, removal, and move source positions
normalize into `[0,n)`. Insert positions normalize into `[0,n]`, so `size`
appends. The move destination is the final position and normalizes against the
pre-move length into `[0,n)`; `size` is invalid. Invalid positional operations
return `IndexError` through `Result`. An integer key passed to keyed subscript
or keyed methods is never interpreted as a position.

An overwrite invoked reentrantly during a key callback reads the value current
at its commit point for `Some(previousValue)`, then commits the outer requested
value. The outer commit therefore wins; a failure before that commit does not
roll back an already committed inner value overwrite.

The shared hashing, callback, iteration, and equality rules are defined in
[`collection-families.md`](collection-families.md).

## Two coordinate systems

An IndexedDict has both key lookup and sequence position, and the operations
name which coordinate they use. For a mapping whose keys are integers,
`get(key)` and `entryAt(position)` remain distinct queries; an integer passed
to a keyed operation is never reinterpreted as an index. Replacing a value
keeps its entry in place, while `move` changes order without changing the
key/value association. Use [`Map<K,V>`](Map.md) when positional access and
reordering are not needed.
