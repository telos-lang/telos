# Universe iteration library

Status: **authoritative for Telos NEXT**.

Semantic ownership: the reusable cursor base classes, concrete cursor types,
source capability and factory types, and module-owned construction functions
under `universe.iteration`. The core protocols (`Iter`, `Iterate`), the
blanket `Iter -> Iterate` conformance, `for`-loop lowering, typed consumers,
and existing adapter names are owned by
[Iteration](../lang/traits/iteration.md).

A pull or adapter callback can suspend under the active execution protocol.
[Concurrent iteration](concurrent-iteration.md) owns generator scopes, receiver
cursors, checkpoints, cancellation and bounded mapping. Generic adapters
borrow their inputs. In particular, reaching a prefix limit does not probe
or close the upstream cursor.

## 1. Module layout and exports

The reusable iteration surface lives under `packages/universe/src/iteration/`
in three unexposed subpackages (`base/`, `cursors/`, `adapters/`) behind the
single `universe.iteration` facade (no `expose` directives):

```text
universe.iteration
├── .telos                      single public facade (no exposed subpackages)
├── iter.telos                  Iter trait (canonical owner)
├── iterate.telos               Iterate trait and Iter -> Iterate blanket
├── factory.telos               IterableSource<I>, iterable(_)
├── base/                       (unexposed)
│   ├── cursor.telos            Cursor<T>
│   ├── indexed_cursor.telos    IndexedCursor<S, T>
│   └── stateful_cursor.telos   StatefulCursor<S, T>
├── cursors/                    (unexposed)
│   ├── pull.telos              PullIter<T>, fromNext, empty, repeat, generate
│   ├── unfold.telos            UnfoldIter<S, T>, unfold, once
│   ├── indexed.telos           IndexedSourceIter<S, T>, fromIndex(_, _)
│   ├── sequential.telos        SequentialSource, SequentialIter<S>, fromIndex(_)
│   └── versioned.telos         VersionedIter<S, T>
└── adapters/                   (unexposed)
    └── chain.telos, filter.telos, flatmap.telos, flatten.telos, indexed.telos,
        inspect.telos, map.telos, skip.telos, take.telos, zip.telos
```

`SequentialSource` is defined in `cursors/sequential.telos` to break the mutual
dependency between `SequentialSource::sequentialCursor` and `SequentialIter<S>`,
and re-exported directly from `universe.iteration`. No subpackage is exposed
directly; callers import all protocols, bases, cursors, sources, adapters, and
constructor selectors from `universe.iteration`.

All public construction functions are exported from `universe.iteration` by
exact selector. Their generic names are not exported into the root prelude.
There is no `Iterators` namespace class, no `Iter.fromNext`, no
`Iterate.fromFactory`, and no `fromFactory` alias for `iterable(_)`.

```telos
import universe.iteration as iter
from universe.iteration import once(_), unfold(_, _), fromIndex(_, _)
```

Existing protocols and adapters remain exported from `universe.iteration` with
unchanged nominal identities.

## 2. Module-owned construction functions

`universe.iteration` exports nine exact constructor selectors (two arities of
`fromIndex`):

| Selector | Generic parameters & inputs | Exact result | Behavior |
|---|---|---|---|
| `fromNext(_)` | `T`; `() -> Option<T>` | `PullIter<T>` | First outer `None` ends traversal |
| `fromIndex(_)` | `S \|= SequentialSource`; `S` | `SequentialIter<S>` | Fresh zero-based cursor over `source` |
| `fromIndex(_, _)` | `S, T`; `S`, `(S, Int) -> Option<T>` | `IndexedSourceIter<S, T>` | First missing position ends traversal |
| `unfold(_, _)` | `S, T`; `S`, `(S) -> Option<(value: T, state: S)>` | `UnfoldIter<S, T>` | Replaces state on `Some` before yielding |
| `once(_)` | `T`; `T` | `UnfoldIter<Option<T>, T>` | Yields one item, preserving inner `None` |
| `empty()` | `T`; none | `PullIter<T>` | Yields no items |
| `repeat(_)` | `T`; `T` | `PullIter<T>` | Repeats the same value or object identity |
| `generate(_)` | `T`; `() -> T` | `PullIter<T>` | Calls `produce` once per item; unbounded |
| `iterable(_)` | `I \|= Iter`; `() -> I` | `IterableSource<I>` | Calls `create` once per `iter` read |

Return types are part of the public contract; changing a constructor's concrete
return type is an observable change even when call syntax is unchanged.

```telos
export fn fromNext<T>(_ produce: () -> Option<T>) -> PullIter<T>
export fn fromIndex<S>(_ source: S) -> SequentialIter<S>
  where S |= SequentialSource
export fn fromIndex<S, T>(_ source: S, _ read: (S, Int) -> Option<T>)
  -> IndexedSourceIter<S, T>
export fn unfold<S, T>(_ initial: S, _ step: (S) -> Option<(value: T, state: S)>)
  -> UnfoldIter<S, T>
export fn once<T>(_ value: T) -> UnfoldIter<Option<T>, T>
export fn empty<T>() -> PullIter<T>
export fn repeat<T>(_ value: T) -> PullIter<T>
export fn generate<T>(_ produce: () -> T) -> PullIter<T>
export fn iterable<I>(_ create: () -> I) -> IterableSource<I>
  where I |= Iter
```

All constructor functions are ordinary module functions with exact selector
import/export identity ([Module Functions](../lang/callables/functions.md)).
Direct type constructors (`PullIter<T>(...)`, `UnfoldIter<S, T>(...)`, etc.)
remain available for explicit instantiation; function calls use ordinary
generic inference.

## 3. Abstract Template Method base classes

Three `Object`-stratum `abstract base` classes provide opt-in shared cursor
lifecycles. Each keeps its invariant state private, exposes a `protected`
primary constructor for subclass chaining only, requires subclasses to
implement one `protected` hook, and seals its lifecycle step with `final`.

```telos
export abstract base class Cursor<T> protected() {
  mut _done: Bool = false

  protected pull() -> Option<T>

  final next -> Option<T> {
    if _done then return None
    let result = self.pull()
    if result.isNone then _done = true
    result
  }
}

export abstract base class IndexedCursor<S, T> protected(
  _source: S,
) is Cursor<T>() {
  mut _index: Int = 0

  protected readAt(_ source: S, _ index: Int) -> Option<T>

  protected final pull() -> Option<T> {
    let result = self.readAt(_source, _index)
    if result.isSome then _index += 1
    result
  }
}

export abstract base class StatefulCursor<S, T> protected(
  mut _state: S,
) is Cursor<T>() {
  protected step(_ state: S) -> Option<(value: T, state: S)>

  protected final pull() -> Option<T> {
    match self.step(_state) {
      Option::Some(result) => {
        _state = result.state
        Option::Some(result.value)
      }
      Option::None => None
    }
  }
}
```

| Base class | Primary header | Private invariant state | Protected hook | Final template step |
|---|---|---|---|---|
| `Cursor<T>` | `protected()` | `mut _done: Bool = false` | `pull() -> Option<T>` | `final next -> Option<T>` |
| `IndexedCursor<S, T>` | `protected(_source: S) is Cursor<T>()` | `mut _index: Int = 0` | `readAt(_ source: S, _ index: Int) -> Option<T>` | `protected final pull() -> Option<T>` |
| `StatefulCursor<S, T>` | `protected(mut _state: S) is Cursor<T>()` | labeled raw field `_state: S` | `step(_ state: S) -> Option<(value: T, state: S)>` | `protected final pull() -> Option<T>` |

Rules governing these bases:

- Direct instantiation of any base class is rejected statically
  (`class.abstract_instantiation`) and dynamically. Subclasses chain via
  `is Cursor<T>()`, `is IndexedCursor<S, T>(...)`, or
  `is StatefulCursor<S, T>(...)` (or symmetric `***super`).
- No reset operation, setter, or accessor exposes `done`, `index`, or
  `_state` outside its declaring class. Ordinary callers cannot invoke `pull`,
  `readAt`, or `step`.
- Subclass overrides of `pull`, `readAt`, or `step` preserve `protected`
  visibility and exact applied signatures. Base calls (`self.pull()`,
  `self.readAt(...)`, `self.step(...)`) dispatch dynamically to the concrete
  subclass override using the subclass's own generic bindings and conformance
  evidence ([Class Instance Fields and Construction](../lang/objects/classes.md#template-method-and-protected-override-dispatch)).
- `final` on `next` and `pull` forbids subclass replacement; it does not
  bypass proxy mediation or dispatch-world semantics
  ([`final` members](../lang/objects/final-members.md)).

### Explicit leaf `Iter` evidence

In the baseline design, the abstract bases do not publish `impl Iter`. Each
concrete cursor declares its own explicit `impl Iter` witness using the
inherited `final next` member:

```telos
impl<T> Iter for PullIter<T> {
  type Item = T
}
```

A value statically typed only as `Cursor<T>` is therefore not guaranteed `Iter`
evidence under the baseline contract. Moving `Iter` conformance onto
`Cursor<T>` requires a separate coherence decision and removal of redundant
leaf implementations.

## 4. Concrete cursor and source types

All concrete cursor and source constructors use labeled raw-field primary class
headers (keeping backing state encapsulated without synthesizing public or
unused private getters) and symmetric `***super` forwarding where they extend a
stateful base:

```telos
export class PullIter<T>(
  _produce: () -> Option<T>,
) is Cursor<T>() {
  protected pull() -> Option<T> = _produce.call()
}

export class UnfoldIter<S, T>(
  ***super,
  _transition: (S) -> Option<(value: T, state: S)>,
) is StatefulCursor<S, T>(***super) {
  protected step(_ state: S) -> Option<(value: T, state: S)>
    = _transition.call(state)
}

export class IndexedSourceIter<S, T>(
  ***super,
  _read: (S, Int) -> Option<T>,
) is IndexedCursor<S, T>(***super) {
  protected readAt(_ source: S, _ index: Int) -> Option<T>
    = _read.call(source, index)
}

export class SequentialIter<S>(
  ***super,
) is IndexedCursor<S, <S as SequentialSource>::Element>(***super)
  where S |= SequentialSource
{
  protected readAt(_ source: S, _ index: Int) -> Option<<S as SequentialSource>::Element>
    = source.elementAt(index)
}

export class IterableSource<I>(
  _create: () -> I,
)
  where I |= Iter
{
  iter -> I = _create.call()
}
```

| Concrete type | Base / own fields | Trait evidence | Associated types |
|---|---|---|---|
| `PullIter<T>` | `Cursor<T>`; `_produce` | `Iter` | `Item = T` |
| `UnfoldIter<S, T>` | `StatefulCursor<S, T>`; `_transition` | `Iter` | `Item = T` |
| `IndexedSourceIter<S, T>` | `IndexedCursor<S, T>`; `_read` | `Iter` | `Item = T` |
| `SequentialIter<S>` | `IndexedCursor<S, <S as SequentialSource>::Element>`; no own fields | `Iter` | `Item = <S as SequentialSource>::Element` |
| `IterableSource<I>` | none; `_create` | `Iterate` | `Item = <I as Iter>::Item`, `Cursor = I` |

## 5. `SequentialSource` capability

```telos
export trait SequentialSource {
  type Element

  elementAt(_ index: Int) -> Option<Self::Element>

  sequentialCursor -> SequentialIter<Self> {
    SequentialIter<Self>(source: self)
  }
}
```

- Positions are logical and zero-based. Negative or out-of-range positions
  return `None`; the first missing position terminates traversal rather than
  skipping a hole.
- An optional element (`Option<T>`) remains distinct from an absent position:
  `Option::Some(Option::None)` yields `None` as an item without ending
  traversal.
- `SequentialSource` is distinct from `Index` and collection `get` operations
  that normalize negative indices.
- `sequentialCursor` creates a fresh cursor starting at index `0` without
  reading elements.
- Conforming to `SequentialSource` does not automatically confer `Iterate`
  evidence. A type integrates with `for` and `Iterate` consumers by declaring
  an explicit `impl Iterate` delegating to `self.sequentialCursor`:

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

## 6. Custom subclass example

Authors who prefer a closure-free cursor may subclass a base directly:

```telos
from universe.iteration import Iter, StatefulCursor

class FibCursor() is StatefulCursor<(Int, Int), Int>(state: (0, 1)) {
  protected step(_ state: (Int, Int)) -> Option<(value: Int, state: (Int, Int))> {
    let (a, b) = state
    Option::Some((value: a, state: (b, a + b)))
  }
}

impl Iter for FibCursor {
  type Item = Int
}
```

`FibCursor` inherits sticky exhaustion and atomic state replacement without
exposing `done` or `_state` to callers.

## 7. Behavioral and error invariants

| ID | Rule |
|---|---|
| `UITER-STICKY-OUTER-NONE` | First outer `None` permanently marks exhaustion. Subsequent `next` reads never invoke callbacks, source reads, or subclass hooks. |
| `UITER-NESTED-OPTION` | `Option::Some(Option::None)` is a present item, never an exhaustion signal. |
| `UITER-LAZY-CTOR` | Constructing a cursor or `IterableSource` never invokes its producer, transition, reader, or factory. |
| `UITER-FACTORY-ONCE` | Each `iter` read on `IterableSource` invokes its factory exactly once. Freshness of independent traversals is a source contract, not proved by the type system. |
| `UITER-COMMIT-ON-SOME` | `IndexedCursor` increments `index` and `StatefulCursor` replaces `_state` only on `Option::Some(...)`, before returning the item. |
| `UITER-ERROR-PROPAGATES` | Exceptions raised in callbacks, `elementAt`, or subclass hooks propagate without converting to `None` or marking exhaustion. Stored `index` and `_state` remain at their pre-call values; external side effects are not rolled back. |
| `UITER-NO-CONCURRENCY` | Cursors carry no reentrancy or concurrent-access guarantee. |
| `UITER-NO-MODULE-PRELUDE` | Generic constructor selectors are exported from `universe.iteration`, not the root prelude. |
| `UITER-DIRECT-ITER` | Native and bespoke cursors may implement `Iter` directly; inheriting a base class is optional. |

## 8. Implementation status and deferred surface

The modules under `packages/universe/src/iteration/{base,cursors,adapters}/`,
`factory.telos`, `VersionedIter`, and all `universe.iteration` facade exports
are implemented in the live Universe source tree. `Array`, `Buffer`, `Bytes`,
`IndexedDict`, `List`, `OrderedSet`, `Slice`, and `Vector` implement
`SequentialSource` and iterate via `SequentialIter`.

All 17 integration tests (including `VersionedIter`) live in
`telos-core/tests/core/collections/iteration_constructors.rs`.

The following items remain unimplemented or separately gated:

| Item | Status / reason |
|---|---|
| Automatic `SequentialSource -> Iterate` conformance (`RIT-C4`) | A blanket `impl<S> Iterate for S where S \|= SequentialSource` overlaps `Iter -> Iterate` and explicit optimized conformances, so coherence rejects it. Associated type defaults are unsupported; inherited-base `Iter` evidence is likewise gated on separate language design. |
| Remaining collection migrations | `Bijection`, `Range`, `Bag`, `MutableBag`, `Map`, `Set`, `MutMap`, `MutSet`, and `RangeMap` retain their specialized/native cursors. |
| `VersionedIter<S, T>` | Implemented and exported from `universe.iteration` (`cursors/versioned.telos`). |
| Deferred selectors | `successors`, `cycle`, bound-reader one-argument `fromIndex`, and standalone adapter convenience functions are outside the baseline contract. |
| Broader callable acceptance (`RIT-C6`) | Accepting arbitrary callable objects (`Family`, `Method`) where `Function` parameters are expected is deferred; no implicit conversion exists. |
| Closure early-`return` contextual typing (`B5`) | Although `EXEC-RETURN-LOCAL` makes `return` inside a closure local, `telos-semantic` still clears `expected_return` on closure entry (`telos-semantic/src/checker/expression.rs`). Early `return None` inside an inferred generic closure (such as `unfold` without an annotated local) can fail inference; `once` in `cursors/unfold.telos` uses an explicitly typed local `let remaining: Option<T> = None`. |
