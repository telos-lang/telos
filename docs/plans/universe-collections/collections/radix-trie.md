# Radix / prefix trie family

## Role

A source-level prefix index for String/Bytes keys and prefix lookup workloads.

Potential public family should be chosen from actual use cases rather than exposing one universal generic trie prematurely.

Candidate types:

```text
StringMap<V> / PrefixMap<V>
ByteTrie<V>
RadixMap<K,V> only if a key-segment capability is designed
```

## Workloads

- routing/path tables;
- compiler symbol/prefix lookup;
- autocomplete;
- static keyword tables;
- HTTP route matching.

The repository already contains package-local trie implementations (for example routing code), which should be studied before adding a Universe type.

## Preferred representation

Compressed radix nodes rather than one node per byte/character:

```text
node
  sharedPrefix
  optional value
  children keyed by next byte/segment
```

Child representation should be adaptive:

- very small: short linear array;
- medium: sorted dense array + binary search;
- large: hash/sorted map based on measured workloads.

Do not hardwire a native hash map into every node.

## UTF-8

A String trie should define whether prefixes operate on UTF-8 bytes or Unicode scalar values.

For identifier/route workloads, byte-prefix semantics over valid UTF-8 are often sufficient and substantially cheaper.

The API must make this choice explicit.

## VM assistance

None initially.

Potential reusable lower-level wins:

- compact immutable byte storage;
- small-array scalar replacement;
- bounds-check elimination;
- static evaluation for keyword tables;
- switch/jump-table lowering for closed static child sets.

## Compiler opportunity

Closed static tries are attractive for compile-time construction and specialization.

A const/static radix table may lower to compact read-only data while retaining the source trie as semantic authority.

## Tests

- empty key;
- prefix of another key;
- divergent byte in middle of compressed prefix;
- Unicode multi-byte boundaries if String-based;
- insert/remove path compression;
- randomized model against Map + prefix filter.
