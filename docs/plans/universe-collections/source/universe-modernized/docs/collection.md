# `universe.collection`

This package contains the general collection types and data structures:
`Array`, `List`, `Vector`, `Slice`, `Buffer`, `Bytes`, `Map`, `Set`,
`OrderedSet`, `IndexedDict`, `Bijection`, `Bag`, `MutableBag`, `Range`,
`Interval`, and `RangeMap`.

Structural `Tuple`, `Pack`, and `Record` types are separate modules in the root
Universe package. Iteration protocols and adapters are in
[`universe.iteration`](iteration.md). Byte and resource APIs are authored in
`collection/bytes.telos`.

```telos
from universe.collection import List, Map, Set
```
