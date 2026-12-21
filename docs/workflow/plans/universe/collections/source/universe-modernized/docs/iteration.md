# `universe.iteration`

This package defines the `Iter` and `Iterate` protocols and the adapters
composed from them. Adapters include map, filter, filter-map, flat-map,
flatten, chain, skip, take, zip, inspect, and indexed iteration.

An `Iter` produces items one at a time. `Iterate` associates a source with an
iterator type. `StrictZipIter` requires both iterators to produce an item at
each step and reports a length mismatch when only one side ends.

```telos
from universe.iteration import Iter, Iterate, MappedIter, StrictZipIter
```
