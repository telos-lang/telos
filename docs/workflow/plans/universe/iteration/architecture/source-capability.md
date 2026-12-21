# Sequential source capability and automatic iteration

Exact surface in [interfaces](interfaces.md); executable candidate definitions
in source/universe/iteration/sources/sequential.telos and cursors/sequential.telos.

```telos
impl<T> SequentialSource for List<T> {
  type Element = T

  elementAt(_ index: Int) -> Option<T> {
    if index < 0 or index >= self.size { return None }
    Option::Some(self[index])
  }
}

impl<T> Iterate for List<T> {
  type Item = T
  type Cursor = SequentialIter<List<T>>
  iter -> Self::Cursor = self.sequentialCursor
}
```

The default sequentialCursor gives convenient direct traversal with only the
source capability. The explicit Iterate impl gives normal for/collect
integration. Replace, never duplicate, existing evidence. The cursor inherits
its source/index/exhaustion state and provides only protected readAt.

```telos
import universe.iteration as iter
let a = grid.sequentialCursor
let b = iter.fromIndex(grid)
```

These produce fresh independent cursor state over the same source identity.
Negative positions return None, not negative indexing. An optional item is not
an absent position. Missing position ends; source owns order and mutation policy.

## Automatic conformance is a separate gate

Do not ship the following blanket as written:
```telos
impl<S> Iterate for S where S |= SequentialSource {
  type Item = <S as SequentialSource>::Element
  type Cursor = SequentialIter<S>
  iter -> Self::Cursor = self.sequentialCursor
}
```

It overlaps with canonical Iter -> Iterate for types satisfying both and
possibly with explicit optimized conformances. Coherence forbids overlap.
Associated type defaults are unsupported (associated-types.md §20.1).
Investigate refinement equations and parent evidence only under existing
rules, ratify any extension explicitly. A fixed Cursor equality cannot
simultaneously allow arbitrary optimized replacement.

Baseline does not depend on automatic conformance or default associated
types. If default sequentialCursor cannot be expressed in current compiler,
use explicit SequentialIter(self) during bring-up and retain module function.
No special-case compiler recognition or invented priority/negative bounds.
