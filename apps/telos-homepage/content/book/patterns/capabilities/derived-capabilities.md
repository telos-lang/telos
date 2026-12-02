# Derived and conditional capabilities

**CAP08–CAP11 · Draft, spec-level and source-backed; examples unverified**

## Intent

Make reusable abilities available when their required evidence is present, without placing unnecessary restrictions on the existence of generic values.

## Derivation is not inheritance

The canonical iteration contract provides a concrete example of blanket adaptation:

```telos
trait Iter {
  type Item
  next -> Option<Self::Item>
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

```telos
impl<I> Iterate for I
  where I |= Iter
{
  type Item = <I as Iter>::Item
  type Cursor = I
  iter -> I = self
}
```

These are authoritative excerpts from [iteration.md](../../../../../../docs/spec/lang/traits/iteration.md). An iterator is a stateful single-pass traversal. The derived iterable capability returns that same traversal; it does not reset the iterator or make it repeatable.

A normal collection can instead implement Iterate with a fresh cursor per read of iter. Generic consumers can accept either source without inventing a nominal collection superclass.

## Distinguish four operations on capabilities

| Mechanism | What happens | Example |
|---|---|---|
| Blanket implication | Existing evidence supplies a general witness | Iter implies Iterate |
| Conditional conformance | An applied type has an ability only under bounds | Hashable pair when its component contracts justify it |
| Promotion | Additional representation or validation establishes a new guarantee | Materialize a finite cursor into repeatable storage |
| Specialization | Stronger evidence admits a different algorithm | Hash-backed deduplication versus linear comparison |

A generic pair need not require hashable components merely to exist. Hashability can be introduced conditionally if its semantic contract and conformance ownership permit it. Conversely, an indexed hash collection requires appropriate key evidence for its fundamental behavior.

## Lawful adaptation

Do not confuse the ability to write an implementation with the existence of a sound general rule. A blanket implementation that fingerprints every byte-representable value is valid only if the representation contract guarantees the necessary canonical and stable encoding. Overlap with existing conformances must respect the language's coherence rules.

Promotion has a cost. Turning a sequential source into a seekable one by buffering requires finiteness, available memory, and a failure policy. The stronger capability is created by a real operational change, not by a type assertion.

## Algorithm choice

A consumer should require traversal when it only traverses, a finite bound when it needs a guaranteed size, and appropriate ordering plus indexed access for a binary search. A hash-based algorithm can have better expected complexity, but its semantics and cost depend on key relations, collisions, memory and workload. Stronger capability evidence is not a benchmark.

## Verification plan

Test the canonical blanket conformance with an iterator consumed as an iterable, including repeated exhaustion. Test a repeatable source with independent cursors. For conditional conformances, test both valid and invalid bounds, and include law/property tests where appropriate. For algorithm specialization, compare outputs as well as measure cost.

References: [traits](../../../../../../docs/spec/lang/objects/traits.md), [iteration](../../../../../../docs/spec/lang/traits/iteration.md), [collection capabilities](../../../../../../docs/spec/lang/traits/collection-capabilities.md), [hashing](../../../../../../docs/spec/lang/traits/hashing.md).
