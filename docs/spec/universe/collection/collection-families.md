# Collection families

Status: **authoritative index for Telos NEXT**, amended 2026-11-16.

This page indexes source-visible collection families and their major semantic
distinctions. Canonical iteration is owned by
[Iteration](../../lang/traits/iteration.md); hash-key admission and equivalence are
owned by [Hashing](../../lang/traits/hashing.md).

## Collection types

| Type | Role | Specification |
|---|---|---|
| `Array<T>` | fixed-size mutable sequence | [Array](Array.md) |
| `Bag<T>` | persistent immutable multiset | [Bag](Bag.md) |
| `Bijection<K,V>` | persistent partial bijection | [Bijection](Bijection.md) |
| `Buffer<T>` | bounded mutable construction sequence | [Buffer](Buffer.md) |
| `Bytes` | mutable octet sequence | [Bytes](Bytes.md) |
| `IndexedDict<K,V>` | identity-bearing ordered dictionary | [IndexedDict](IndexedDict.md) |
| `List<T>` | mutable resizable sequence | [List](List.md) |
| `Map<K,V>` | persistent immutable hash map | [Map](Map.md) |
| `MutMap<K,V>` | mutable hash map | [MutMap](MutMap.md) |
| `Set<T>` | persistent immutable hash set | [Set](Set.md) |
| `MutSet<T>` | mutable hash set | [MutSet](MutSet.md) |
| `MutableBag<T>` | mutable multiset | [MutableBag](MutableBag.md) |
| `OrderedSet<T>` | identity-bearing ordered set | [OrderedSet](OrderedSet.md) |
| `RangeMap<K,V>` | persistent interval mapping | [RangeMap](RangeMap.md) |
| `Range` | lazy numeric interval/iteration source | [Range](Range.md) |
| `Slice<T>` | read-only sequence view | [Slice](Slice.md) |
| `Vector<T,N>` | immutable static-extent sequence | [Vector](Vector.md) |

Supporting interval types are [Bound](Bound.md) and [Interval](Interval.md).
Tuple, Record and Pack are structural products and are owned by
[Structural reflection](../../lang/structural/reflection.md) plus their typing specs.

## Persistent versus mutable hash collections

The canonical hash map/set families occur in persistent/mutable pairs:

```text
Map<K |= Hash, V>  <->  MutMap<K |= Hash, V>
Set<T |= Hash>     <->  MutSet<T |= Hash>
```

Persistent Map/Set are `Value` collections. Mutable peers are
identity-bearing `Object` collections and do not conform to `Hash`.

Both sides use the same canonical key equivalence and preserve the first stored
representative of each key class.

## Iteration

Collections implement `Iterate` with typed cursor/item contracts. Persistent
collections can retain immutable source state safely. Mutable hash peers use
fail-fast mutation versions for active traversals.

## Legacy collection families

Several older identity-bearing keyed collections (`OrderedSet`,
`IndexedDict`, `Bijection`, and parts of the bag family) still contain
legacy native key machinery and have not all completed the new generic
`Hash`-bound migration. Their individual pages/source remain the authority
for those APIs until migrated.

The former blanket statement that hash-keyed collections add no `Hash`
requirement is superseded for Map/Set/MutMap/MutSet by the accepted
[Hashing](../../lang/traits/hashing.md) contract.
