# Status

> [T0235 — Track reusable Universe iteration capabilities](../../../../tasks/closed/universe.iteration-capabilities.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.

RETIRED. The [closed ticket](../../../../tasks/closed/universe.iteration-capabilities.md) records the focused checks. The notes below describe the plan before retirement.

All baseline capabilities, `VersionedIter`, documentation examples, the
three-subpackage unexposed layout (`base/`, `cursors/`, `adapters/`) behind the
`universe.iteration` facade, the 8 sequential collection migrations (`Array`,
`Buffer`, `Bytes`, `IndexedDict`, `List`, `OrderedSet`, `Slice`, `Vector`), and
all 17 integration tests (`telos-core/tests/core/collections/iteration_constructors.rs`)
are integrated into the live tree. The normative specification lives at
`docs/spec/universe/iteration.md`.

## Remaining Deferred Items (tracked in spec §8)

- Automatic `SequentialSource -> Iterate` conformance (`RIT-C4`)
- Remaining specialized/native collection cursors (`Bijection`, `Range`, `Bag`, `MutableBag`, `Map`, `Set`, `MutMap`, `MutSet`, `RangeMap`)
- Deferred selectors (`successors`, `cycle`, bound-reader `fromIndex`)
- Broader callable acceptance (`RIT-C6`)
- Closure early-`return` contextual typing (`B5`)

Preserve unrelated active worktree changes. No commits made.
