# Public interfaces — revised candidate contract

Status: selected plan direction, not a normative language specification or
implementation certification. Use the existing module-method system in
docs/spec/lang/callables/functions.md; exact selectors are the import/export
unit. All types below are nominal unless explicitly stated.

## 1. Public entry module

```telos
import universe.iteration as iter
from universe.iteration import once(_), unfold(_, _), fromIndex(_, _)
```

All public construction functions are available on universe.iteration.
Do not export their generic names to the root prelude. Direct type constructors
remain available for explicit instantiation; function calls permit normal
generic inference. No Iterators class, Iter.fromNext, Iterate.fromFactory or
duplicate fromFactory/singleton alias. Existing protocols and adapters retain
their public contracts.

| Selector | Generic parameters and arguments | Exact result | Contract |
|---|---|---|---|
| fromNext(_) | T; () -> Option<T> | PullIter<T> | First outer None ends |
| fromIndex(_) | S |= SequentialSource; S | SequentialIter<S> | Fresh zero-based cursor |
| fromIndex(_, _) | S,T; S, (S, Int) -> Option<T> | IndexedSourceIter<S,T> | First missing position ends |
| unfold(_, _) | S,T; S, (S) -> Option<(value:T,state:S)> | UnfoldIter<S,T> | Replace state on Some |
| once(_) | T; T | UnfoldIter<Option<T>,T> | One item including inner None |
| empty() | T; no arguments | PullIter<T> | No items |
| repeat(_) | T; T | PullIter<T> | Same value/identity, infinite |
| generate(_) | T; () -> T | PullIter<T> | Fresh invocation, infinite |
| iterable(_) | I |= Iter; () -> I | IterableSource<I> | One factory invocation per iter read |

Nine exact selectors (two fromIndex arities). Return types are intentional;
changing them later requires compatibility review, even if call syntax holds.

## 2. Declaration signatures

These are interface excerpts (bodies in source/), not a second source grammar.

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

## 3. Behavioral contracts (unchanged)

```telos
trait Iter {
  type Item
  next -> Option<Self::Item>
  // Existing adapters/consumers unchanged.
}

trait Iterate
  where Self::Cursor |= Iter,
        <Self::Cursor as Iter>::Item == Self::Item
{
  type Item
  type Cursor
  iter -> Self::Cursor
}
```

The existing blanket Iter -> Iterate returns self. No new blanket introduced.
An iterable is not necessarily independently repeatable; repeatability is a
source contract. Runtime for evaluates source and acquires cursor once.

## 4. Abstract bases — public opt-in extension surface

| Type | Construction | Protected hook | Final operation | Private state |
|---|---|---|---|---|
| Cursor<T> | init Self() | pull() -> Option<T> | next -> Option<T> | _done: Bool |
| IndexedCursor<S,T> is Cursor<T> | init Self(_ source:S) | readAt(_ source:S, _ index:Int) -> Option<T> | pull() -> Option<T> | _source:S, _index:Int |
| StatefulCursor<S,T> is Cursor<T> | init Self(_ initial:S) | step(_ state:S) -> Option<(value:T,state:S)> | pull() -> Option<T> | _state:S |

Base initializers are lifecycle entry points for subclasses; abstract classes
cannot be instantiated. Each derived initializer calls super first. No reset,
setters, accessors to private state, direct hook access by ordinary callers, or
implicit allocation of a superclass object. Protected overrides preserve
visibility and exact applied signatures. Final next/pull prevent replacement
but do not bypass Telos interception/dispatch-world semantics.

Baseline **explicit leaf Iter evidence**, not a blanket and not a conformance
on the abstract base: inherited behavior witnesses next. Thus a value widened
to Cursor<T> is not promised Iter evidence by this plan. If C0 proves coherent
inherited conformance, a separate design decision may move evidence to Cursor
and remove leaf impls together. Never publish both strategies unexamined.

## 5. Concrete type interfaces

| Type | Public init arguments | Own behavior/fields | Evidence |
|---|---|---|---|
| PullIter<T> | produce: () -> Option<T> | pull; producer | Iter.Item=T |
| UnfoldIter<S,T> | initial:S, transition:(S)->Option<(value:T,state:S)> | step; transition | Iter.Item=T |
| IndexedSourceIter<S,T> | source:S, read:(S,Int)->Option<T> | readAt; reader | Iter.Item=T |
| SequentialIter<S> | source:S, S |= SequentialSource | readAt; no fields | Iter.Item=<S as SequentialSource>::Element |
| IterableSource<I> | create:()->I, I |= Iter | iter; factory | Iterate.Item=<I as Iter>::Item, Cursor=I |

All constructor arguments positional. VersionedIter<S,T> remains experimental:
init Self(_ source:S, version version:Int, validate validate:(S,Int)->Unit,
read read:(S,Int)->Option<T>), protected readAt validates then reads, Item=T.
Not exported by baseline barrels.

## 6. SequentialSource

```telos
export trait SequentialSource {
  type Element
  elementAt(_ index: Int) -> Option<Self::Element>

  sequentialCursor -> SequentialIter<Self> {
    SequentialIter<Self>(self)
  }
}
```

Required evidence is Element and elementAt; default getter has no side
effects or source reads except normal allocation. A fresh cursor begins at
zero; negative or missing positions are absent, holes end traversal. This
trait is distinct from arbitrary Index and collection get (negative index
normalization). Implementing it does not yet imply Iterate; a collection can
write explicit Item, Cursor and iter = self.sequentialCursor. Default witness
and cyclic module dependency must be semantically probed; direct constructor
fallback does not change capability or retrieval behavior.

## 7. Invariants

- First outer None is sticky; Some(None) remains an item. Calls after exhaustion
  never reach callbacks, source reads, version checks or transition hooks.
- No producer/factory invocation during construction. A factory invocation
  occurs exactly once per iter read; source identity/capture not copied.
- On successful indexed retrieval, advance position once before yield;
  successful transition replaces state before yield. No silent overflow;
  checked arithmetic behavior is a pre-publication gate.
- Errors propagate without converting to None or marking exhaustion. Stored
  state/index unchanged before successful commit; referenced object or callback
  effects are not rolled back. No reentrant/concurrent safety promise.
- Native and bespoke cursors may implement Iter directly; inheritance optional.
- Preserve actual mutation, ordering, complexity and strict zip error policies.

## 8. Deferred surface (not exported)

- StatefulCursor is included in candidate source, gated on C1 value and
  performance review; if rejected, UnfoldIter can own its state directly.
- Bound-reader one-argument fromIndex shares selector with source capability;
  add only after typed callable capability and overlap/route selection verified.
  Candidate result BoundIndexedIter<T> (exact callable representation to decide).
- Broader Family/Method/object acceptance must preserve exact shape/receiver
  and ordinary dispatch, not implicit Function conversion.
- successors<T>(_ initial:T, _ step:(T)->Option<T>) -> SuccessorIter<T>
  candidate; first item must precede successor invocation. Not in baseline.
- cycle, standalone adapter convenience functions, repeatability-specific
  capability and arbitrary automatic Iterate derivation require separate review.
