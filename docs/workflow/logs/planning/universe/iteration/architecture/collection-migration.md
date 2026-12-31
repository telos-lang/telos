# Collection migration

One family per checkpoint slice; coordinate with COLL007 D028/D031 and active
performance work. Preserve exact Cursor compatibility and semantics.

| Source | Candidate | Policy |
|---|---|---|
| Array, Slice, Vector<T,N> | SequentialIter | fixed bounds, direct/raw reads, const N |
| List | SequentialIter | existing live size and sticky done, strict indexing |
| Bytes | SequentialIter or native | Int, no copy/boxing regression |
| Buffer | SequentialIter | live initialized prefix, no resurrection after end |
| OrderedSet, IndexedDict | indexed source | order, optional at/entryAt and labeled product |
| Bijection | evaluate entry cursor | preserve order/snapshot and complexity |
| MutMap, MutSet | versioned or retain | capture version once, active validate before bounds/read |
| Map/MutMap keys/values | MappedIter or wrapper | projection, validation/error timing, nominal compatibility |
| Range | unfold or retain | integer validation and timing, inclusive/exclusive/open upper |
| Bag | retain or unfold | multiplicity, keys snapshot |
| MutableBag | retain | live policy; R005 independent |
| Map, Set | retain native | persistent leaf/order cursor, Hash evidence |
| RangeMap, rope, ring buffer, persistent vector | evaluate individually | maintain asymptotics and active migration |

VersionedIter candidate inherits IndexedCursor<S,T>, owns version, validator
and reader. Cursor.next handles exhaustion; IndexedCursor.pull handles position;
protected readAt validates then reads. No callback/validation after exhaustion.
An exception is not exhaustion. No new native APIs just for factoring.

Audit exported names and exact associated Cursor use across packages/docs,
reflection/artifacts. Retain delegating wrappers if needed; changing concrete
Cursor is observable. Do not assume type aliases preserve nominal identity.
Ratify breaking changes and migrate clients together.

Never replace linear tree traversal with repeated O(log n) or O(n) lookups.
Compare construction, first item, whole traversal, exhaustion, allocation,
GC and dispatch; preserve native fast paths. Inlining/scalar replacement only
with evidence, method-world guards and exception parity.

Adapter migration: use Cursor<T> for map/filter and evaluate remaining adapters
one by one. Preserve sibling types, exact nominal identity, exception timing,
strict zip mismatch behavior and laziness. Physical relocation is optional.
