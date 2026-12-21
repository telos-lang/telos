# Planned Telosdoc — iteration foundations

## `Iter`

````telos
/// A stateful, single-pass traversal that produces items sequentially.
///
/// An `Iter` represents one traversal in progress. Reading `next` advances
/// that traversal and returns the next item when one is available.
///
/// Iterators are consumable. Each read advances the same traversal. Once an
/// iterator is exhausted, subsequent reads remain exhausted.
///
/// ## Laziness
///
/// Iterator adapters such as `map`, `filter`, and `take` are lazy: creating
/// the adapter does not require consuming the source. Work occurs as items are
/// requested.
///
/// An iterator may be finite or unbounded. Operations that require complete
/// traversal are therefore inappropriate for an unbounded source.
///
/// ## When to use
///
/// Use `Iter` when an operation consumes values incrementally or maintains
/// traversal state. Use [`Iterate`] for a value that can provide a traversal
/// through its `iter` property.
trait Iter {
  /// Type of item produced by this iterator.
  type Item

  /// Advances the iterator and returns the next item.
  ///
  /// Once this returns `None`, later reads must continue to return `None`.
  next -> Option<Self::Item>
  ...
}
````

## `Iterate`

````telos
/// Describes a value that can provide an iterator over its items.
///
/// `Iterate` is the source-side iteration capability. Its `iter` property
/// produces the cursor used to traverse the source in iteration order.
///
/// `Iterate` does not by itself promise repeatable traversal. Collections
/// typically return a fresh independent cursor from `iter`, while an `Iter`
/// may implement `Iterate` by returning itself.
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

## Critical relationship

The comments deliberately avoid saying that `Iterate` *always* means repeatable traversal because current Universe explicitly provides an `Iterate` implementation for every `Iter`, where `iter` returns `self`. The stronger repeatability/freshness contract belongs on concrete collections or a future dedicated source capability if one is introduced.

## High-value method comments

````telos
/// Lazily transforms each remaining item.
///
/// `f` is invoked as the returned iterator is consumed, not when `map` is
/// called.
map<U>(_ f: (Self::Item) -> U) -> MappedIter<Self, U>

/// Lazily retains remaining items for which `pred` returns `true`.
filter(_ pred: (Self::Item) -> Bool) -> FilterIter<Self>

/// Returns the item at zero-based iteration position `n`.
///
/// Traversal stops as soon as the position is reached or the source ends.
///
/// @param n — Non-negative zero-based iteration position.
/// @returns The item at `n`, or `None` when the source ends first.
/// @raises ArgumentError — When `n` is negative.
nth(_ n: Int) -> Option<Self::Item>

/// Counts all items by traversing the source.
///
/// This consumes a traversal and does not assume constant-time collection
/// size. It does not terminate for an unbounded source.
count -> Int
````

## Editorial notes

- “Cursor” is useful when describing traversal state, but `Iter` remains the public trait name; do not introduce a second informal abstraction unless needed.
- The most important guarantee is sticky exhaustion. It belongs directly on `next`.
- Laziness should be stated once at the trait level and selectively repeated on adapters where it changes evaluation behavior.
- Do not falsely promise repeatability from `Iterate`; document freshness on concrete iterable sources.