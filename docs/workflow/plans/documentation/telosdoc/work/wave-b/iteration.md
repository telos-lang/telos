# WIP — `Iter` and `Iterate`

**Targets:**

- `packages/universe/src/iteration/iter.telos`
- `packages/universe/src/iteration/iterate.telos`

**Status:** first production-shaped draft

## `Iter`

### Suggested module comment

````telos
//! Stateful single-pass iteration.
//!
//! [`Iter`] represents one traversal in progress. Iterator adapters are lazy
//! and produce new cursors that consume their sources as items are requested.
````

### Trait comment

````telos
/// A stateful, single-pass traversal that produces items sequentially.
///
/// An `Iter` represents one traversal in progress. Reading `next` advances
/// that traversal and returns the next item when one is available.
///
/// Iterators are consumable. Once an iterator is exhausted, later reads remain
/// exhausted.
///
/// ## Laziness
///
/// Adapters such as `map`, `filter`, `flatMap`, `skip`, and `take` are lazy:
/// creating the adapter does not consume the source. Work occurs as items are
/// requested from the returned cursor.
///
/// An iterator may be finite or unbounded. Operations that require complete
/// traversal therefore do not terminate for an unbounded source.
///
/// ## When to use
///
/// Use `Iter` when an API receives or returns a traversal already in progress.
/// Use [`Iterate`] for a value that can provide a traversal through `iter`.
trait Iter {
  /// Type of item produced by this iterator.
  type Item

  /// Advances this iterator and returns the next item.
  ///
  /// Once this returns `None`, later reads must continue to return `None`.
  next -> Option<Self::Item>
  ...
}
````

### Adapter comments

These methods already have mostly good concise comments. Tighten them around evaluation behavior rather than repeating parameter/result boilerplate.

#### `map`

````telos
/// Lazily transforms each remaining item.
///
/// `f` is invoked as the returned iterator is consumed, not when `map` is
/// called.
map<U>(_ f: (Self::Item) -> U) -> MappedIter<Self, U>
````

#### `filter`

````telos
/// Lazily yields remaining items for which `pred` returns `true`.
filter(_ pred: (Self::Item) -> Bool) -> FilterIter<Self>
````

#### `flatMap`

````telos
/// Lazily maps each remaining item to an iterable and yields the inner items
/// in order.
flatMap<S>(_ f: (Self::Item) -> S) -> FlatMapIter<Self, S>
  where S |= Iterate
````

#### `chain`

````telos
/// Lazily yields this iterator's remaining items followed by `other`.
chain<J>(_ other: J) -> ChainIter<Self, J>
  where J |= Iter, <J as Iter>::Item == Self::Item
````

#### `zip`

````telos
/// Lazily pairs items with `other` in traversal order.
///
/// @raises ZipLengthMismatchError — When one iterator ends before the other.
zip<J>(_ other: J) -> StrictZipIter<Self, J>
  where J |= Iter
````

## `Iterate`

### Suggested module comment

````telos
//! Source-side iteration and traversal algorithms.
//!
//! [`Iterate`] describes values that can provide an [`Iter`] cursor and
//! supplies common traversal operations in terms of that cursor.
````

### Trait comment

````telos
/// Describes a value that can provide an iterator over its items.
///
/// `Iterate` is the source-side iteration capability. Its `iter` property
/// produces the cursor used to traverse the source in iteration order.
///
/// `Iterate` does **not** by itself promise repeatable traversal. Collections
/// typically return a fresh independent cursor, while an [`Iter`] may conform
/// to `Iterate` by returning itself.
///
/// Concrete source types should document whether successive calls to `iter`
/// are independent when that distinction matters.
///
/// ## When to use
///
/// Accept `Iterate` when an algorithm needs to traverse a source but should
/// not require a particular collection representation. Accept [`Iter`] when
/// the caller is explicitly handing over a traversal already in progress.
trait Iterate
  where
    Self::Cursor |= Iter,
    <Self::Cursor as Iter>::Item == Self::Item
{
  /// Type of item produced by this source.
  type Item

  /// Iterator type used to traverse this source.
  type Cursor

  /// Returns an iterator over this source in iteration order.
  iter -> Self::Cursor
  ...
}
````

## Traversal methods

Most `Iterate` defaults consume `self.iter` and should remain concise. Add stronger documentation only when the traversal has a non-obvious termination, short-circuit, equality, or allocation contract.

### `count`

````telos
/// Counts all items by traversing the source.
///
/// This operation does not use a collection's stored size unless the concrete
/// type overrides it. It does not terminate for an unbounded source.
count -> Int
````

### `any`

````telos
/// Tests whether at least one item satisfies `f`.
///
/// Traversal stops at the first matching item.
any(where f: (Self::Item) -> Bool) -> Bool
````

### `all`

````telos
/// Tests whether every item satisfies `f`.
///
/// Traversal stops at the first non-matching item. An empty source returns
/// `true`.
all(where f: (Self::Item) -> Bool) -> Bool
````

### `find`

````telos
/// Returns the first item satisfying `f` in iteration order.
///
/// Traversal stops when a match is found.
///
/// @returns The first matching item, or `None` when there is no match.
find(where f: (Self::Item) -> Bool) -> Option<Self::Item>
````

### `contains`

````telos
/// Tests whether iteration yields an item equal to `x` under ordinary `==`.
///
/// This is a linear traversal operation. Hash-keyed collections may provide
/// more specialized membership operations with canonical key-equivalence
/// semantics.
contains(_ x: Self::Item) -> Bool
````

### Collection conversions

Conversion methods such as `toList`, `toSet`, and `toMap` should state ordering and duplicate-key behavior where relevant, but they do not need to repeat the entire `Iterate` contract.

## Critical implementation relationship

The current Universe explicitly contains:

```telos
impl<I> Iterate for I
  where I |= Iter
{
  type Item = <I as Iter>::Item
  type Cursor = I
  iter -> I = self
}
```

This is why `Iterate` must not be documented as inherently repeatable or as always producing a fresh cursor.

## Review flags

- `SPEC-STICKY-RESOLVED`: `docs/spec/next/iteration/iterator.md` owns sticky exhaustion; the staged `next` contract is authoritative.
- `CHECK-UNBOUNDED`: retain nontermination warnings only on operations that genuinely require full traversal.
- `CHECK-CONTAINS`: preserve the distinction between ordinary `Iterate.contains` (`==`) and Set/Map keyed membership.
- `CHECK-FRESHNESS`: concrete collections should say “fresh iterator” only where their implementation/contract guarantees it.
- `NO-CURSOR-FACTORY-CLAIM`: do not use “repeatable iterable” as a synonym for `Iterate`; a future stronger source/factory capability may own that contract.