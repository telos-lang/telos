# Iteration

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: `Iter`, `Iterate`, the iterator/iterable relationship,
and the current core adapter naming.

## Stateful traversal

```telos
trait Iter {
  type Item
  next -> Option<Self::Item>
}
```

An `Iter` is a stateful single-pass traversal. After it first returns
`None`, subsequent reads of `next` remain `None`.

## Iterable source

```telos
trait Iterate
  where Self::Cursor |= Iter,
        <Self::Cursor as Iter>::Item == Self::Item
{
  type Item
  type Cursor
  iter -> Self::Cursor
}
```

Each read of `iter` creates the traversal defined by the source. For an
ordinary repeatable collection this is a fresh independent traversal.

An iterator is itself iterable through the canonical blanket conformance:

```telos
impl<I> Iterate for I
  where I |= Iter
{
  type Item = <I as Iter>::Item
  type Cursor = I
  iter -> I = self
}
```

## `for`

A runtime `for` loop evaluates the source, obtains `iter` once, and advances
that cursor through repeated `next` reads.

Static structural iteration over compiler-known packs/rows is a distinct
static-evaluation mechanism.

## Typed consumers

Consumers preserve `Self::Item`; they do not erase collection results to
`Dynamic`. Operations such as `group` and `toSet` add `Hash` bounds only
where the result requires hash-key evidence.

A generic linear `contains` may remain unbounded because ordinary `==` is
available on every value. Hash collections use their stronger canonical key
relation instead; see [Hashing](hashing.md).

## Current adapter names

The Universe currently exposes iterator adapters including
`MappedIter`, `FilterIter`, `FilterMapIter`, `FlatMapIter`,
`FlattenIter`, `ChainIter`, `SkipIter`, `SkipWhileIter`, `TakeIter`,
`TakeWhileIter`, `MapWhileIter`, `InspectIter`, `IndexedIter`, and
`StrictZipIter`.

The older proposal name `ZipIter` is not the current public name.

## Reusable cursor library

The Universe ships opt-in `abstract base` Template Method cursor bases
(`Cursor<T>`, `IndexedCursor<S, T>`, `StatefulCursor<S, T>`), concrete cursors
(`PullIter<T>`, `UnfoldIter<S, T>`, `IndexedSourceIter<S, T>`,
`SequentialIter<S>`), the `SequentialSource` capability, `IterableSource<I>`,
and nine module-owned constructor selectors on `universe.iteration`. Their
signatures, invariants, and migration status are owned by
[Universe iteration library](../../universe/iteration.md).

Implementation note: per `EXEC-RETURN-LOCAL`, `return` inside a closure exits
only that closure, but `telos-semantic` still clears `expected_return` on
closure entry (`telos-semantic/src/checker/expression.rs`), so an unannotated
early `return None` inside an inferred generic closure (for example, `unfold`)
can fail generic inference until contextual return typing is wired.

## Normative invariants

| ID | Rule |
|---|---|
| ITER-NEXT-STICKY | once next returns None it remains exhausted |
| ITER-SELECTOR | the iterable getter is iter |
| ITER-BLANKET | every Iter is Iterate with itself as Cursor |
| ITER-CURSOR-TYPE | Cursor is the traversal type, not a separate position protocol |
| ITER-TYPED-CONSUMERS | generic consumers preserve item/result types |
