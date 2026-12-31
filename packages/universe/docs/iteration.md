# `universe.iteration`

This package serves as a single public facade over the `Iter` and `Iterate`
protocols, opt-in abstract cursor base classes (`Cursor`, `IndexedCursor`,
`StatefulCursor`), concrete reusable cursors (`PullIter`, `UnfoldIter`,
`IndexedSourceIter`, `SequentialIter`, `VersionedIter`), source helpers
(`SequentialSource`, `IterableSource`), module-owned constructor functions
(`fromNext`, `fromIndex`, `unfold`, `once`, `empty`, `repeat`, `generate`,
`iterable`), and lazy composable adapters (`MappedIter`, `MapWhileIter`,
`FilterIter`, `FilterMapIter`, `FlatMapIter`, `FlattenIter`, `ChainIter`,
`SkipIter`, `SkipWhileIter`, `TakeIter`, `TakeWhileIter`, `StrictZipIter`,
`IndexedIter`, `InspectIter`).

Internal subpackages (`base`, `cursors`, `adapters`) are not exposed; import
everything from `universe.iteration`.

An `Iter` produces items one at a time. `Iterate` associates a source with an
iterator type. `StrictZipIter` requires both iterators to produce an item at
each step and reports a length mismatch when only one side ends.

```telos
from universe.iteration import Iter, Iterate, MappedIter, StrictZipIter
```
