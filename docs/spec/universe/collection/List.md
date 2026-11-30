# `List<T>`

`List<T>` is a mutable, dynamically resizable sequence. Its generic argument
describes the source-level element type; it does not imply a numeric conversion
or a separate collection identity for each runtime allocation. `List()`
creates a fresh empty list. `List.withCapacity(n)` creates an empty list after
reserving capacity and requires a nonnegative `n`.

## Reading and writing

- `size` reports the number of elements. `first` and `last` return `None` for
  an empty list and `Some(value)` otherwise.
- `at(index)` uses the collection's direct indexed access and fails for an
  invalid index. `get(index)` returns `Option` and accepts negative indices
  relative to the end. `get(index, orElse:)` calls its fallback only when the
  index is absent.
- Bracket read access supports the specified index/default and range forms.
  Range access returns a fresh List containing the selected values. It does not
  create a mutable aliasing slice.
- `append`, `prepend`, `insert`, `remove`, `swap`, `removeAll`, indexed
  assignment, and `replace` mutate the receiver. `append` and the insertion
  operations do not change the identity of the List.
- `iter` returns a fresh iterator beginning at the first current element.
  The canonical `Iter`/`Iterate` laws are owned by
  [`../../../specs/iterator.md`](../../next/iteration/iterator.md).

`join` builds a String by calling each element's string conversion, with an
optional separator. `toMap(merging:)` delegates entry construction and duplicate
key handling to the provided merge callable.

## Equality and literals

List equality is structural and order-sensitive. Mutability does not make
ordinary equality identity-based. Its hash behavior follows the accepted
collection hashability rules; mutable Lists cannot be `Map` keys or `Set`
members.

Bracket literals may select `List<T>` when the expected type is unique. Their
syntax, family selection, evaluation order, and defaults are owned by
[`../../lang/collection/sequence-literals.md`](../../lang/collection/sequence-literals.md). A named `List<T>` constructor
remains available when a List is required directly.

Implementations may use a native growable backing store, but capacity and
physical representation are not part of the source value's identity.

## Choosing a List

Use a List when later operations need to insert, remove, or replace elements
without changing the collection family. A runtime bracket literal defaults to
Array, so a literal intended to be resizable needs a unique `List<T>` context
or a named List construction. A List range read returns a fresh List; it does
not share storage with the original. Use [`Slice<T>`](Slice.md) when a retained
read-only view is required.
