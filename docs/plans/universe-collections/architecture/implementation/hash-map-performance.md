# Hash Map / Set performance implementation plan

## Scope

This plan improves the existing canonical hash-keyed families without changing their public semantics:

- Map / Set;
- MutMap / MutSet;
- shared persistent HAMT;
- shared mutable ordered-hash lookup;
- persistent encounter-order index.

It does not replace the source-first BTree work and does not introduce a second hash-map policy.

## Current representation recap

Persistent keyed collections:

```text
PersistentKeyedObject
  root        persistent HAMT keyed by canonical Hash evidence
  order       persistent 32-way ordinal index
  orderDepth
  orderLen    all ordinals ever issued
  len         live classes
```

Each live entry stores:

```text
[key representative, mapped value, ordinal, cached key hash]
```

Mutable peers use:

```text
Vec<Entry>
HashMap<hash, Vec<slot>>
reentrantDepth
mutationVersion
```

## Immediate safe mechanical optimizations

These do not depend on new public semantics.

### P1 — exact-bit no-op persistent replacement

Current persistent-keyed upsert has an `Upsert::Unchanged` outcome but Map replacement currently rebuilds an entry/root/order path even when the mapped value is already exactly identical.

Use:

```rust
entry_value(old_entry).same_bits(value)
```

not ordinary Value equality.

Why:

- Map source contract describes ===-identical replacement as a semantic no-op;
- no user callback is needed;
- preserves representative/ordinal;
- removes entry allocation;
- removes HAMT path-copy;
- removes order-index path-copy;
- returns original Map value.

Planning draft:

```text
source/telos-core/primitive/persistent_keyed.rs
```

### P2 — allocation-free mutable bucket probe

Current `ordered_hash::locate_key` copies:

```rust
bucket(bucket).to_vec()
```

for every lookup so no heap borrow crosses user hash/equality callbacks.

Instead:

1. compute bucket under the reentrant lock;
2. read candidate count;
3. copy one numeric slot;
4. release heap borrow;
5. copy candidate key;
6. run equality under lock;
7. repeat.

Structural mutation cannot occur during hash/equality callbacks, and no user code runs between callbacks, so bucket shape is stable for this operation.

This removes a heap allocation from:

- MutMap;
- MutSet;
- MutableBag;
- IndexedDict;
- OrderedSet.

Planning draft:

```text
source/telos-core/primitive/ordered_hash.rs
```

### P3 — allocation-free persistent collision probes

Persistent HAMT collision nodes are immutable.

Current lookup/insert-preflight/remove-preflight clones collision entries to Vec solely to release the heap borrow before key equality.

Read one immutable pair per iteration, release borrow, then invoke equality.

Keep commit-time copies that actually construct a new persistent collision node.

Planning draft:

```text
source/telos-core/primitive/persistent_hash.rs
```

### P4 — direct persistent order scan for hash digest

`Map.hash` currently materializes `live_entries: Vec<ObjRef>` before hashing mapped values.

Use the existing ordinal cursor:

```text
cursor = 0
while next_live(...):
  copy key hash + value
  release heap borrow
  hash value
```

No entry-vector allocation; callback order remains encounter order even though digest is order independent.

`Set.hash` / `key_hash_digest` can similarly scan without an intermediate Vec because it runs no user callback itself.

Planning drafts:

```text
source/telos-core/primitive/map.rs
source/telos-core/primitive/persistent_keyed.rs
```

## Bulk construction and conversion

### Problem

Current callback-free mutable -> persistent freeze does:

```rust
entries: Vec<(Value, i64, Value)>
persistent_keyed::from_hashed_entries(vm, entries)
```

and persistent -> mutable helpers often call `live_entries`, which itself allocates a Vec.

This creates avoidable O(n) temporary host buffers around an operation already constructing O(n) target state.

### PersistentKeyedBuilder

Introduce an internal builder:

```text
PersistentKeyedBuilder
  acc: PersistentKeyedObject

pushDistinctHashed(vm,key,hash,value)
finish() -> PersistentKeyedObject
```

Properties:

- callback free;
- requires caller to guarantee distinct key classes;
- consumes cached canonical hashes;
- appends encounter ordinals in source order;
- allocates only target entry/HAMT/order structures;
- no intermediate Vec of all entries.

Consumers:

- MutMap.freeze;
- MutSet.freeze;
- bulk Map/Set literal lowering after duplicate validation;
- future bulk hash collection construction;
- compaction rebuild.

Do not expose as Telos API.

### Persistent -> mutable conversion

Replace `live_entries()` collection with cursor-at-a-time copying.

For each ordinal:

1. copy key/value/hash into scalar locals;
2. release source heap borrow;
3. insert into destination mutable backing using cached hash;
4. continue.

No key callback.

## Persistent encounter-order tombstones

### Problem

Persistent removal writes nil at the old ordinal and leaves:

```text
orderLen = historical ordinals issued
len      = current live entries
```

Iteration scans tombstones linearly through historical ordinal space.

A long-lived update chain can therefore have:

```text
len << orderLen
```

and current-version traversal cost becomes proportional to historical churn rather than current size.

### Semantic constraint

Encounter order of live entries is observable.

Internal ordinal numbers are not public.

Therefore a newly produced persistent Map may compact ordinals as long as:

- live entry order is unchanged;
- stored representatives are unchanged;
- mapped values are unchanged;
- older persistent versions remain untouched;
- key equivalence/hash evidence is preserved.

### Compaction rebuild

A compacted result must rebuild both:

- encounter-order index;
- HAMT payload entries,

because each entry stores its ordinal and the HAMT payload points at that entry object.

Use cached hashes; do not rerun user callbacks.

### Trigger

Do not compact every removal.

Initial measurement candidate:

```text
orderLen >= 64
and
orderLen > 2 * max(len,1)
```

Alternative ratios 3x / 4x should be benchmarked.

### Commit strategy

When a successful remove crosses the threshold:

- finish the logical removal preflight;
- build compact target directly from remaining live entries if possible;
- avoid first constructing a tombstoned intermediate root and then rebuilding it.

Failure must leave the source persistent Map untouched.

### Metrics

Track:

- live len;
- orderLen;
- tombstone ratio;
- order-index nodes visited per yielded entry;
- compaction count;
- compaction copied entries;
- retained bytes before/after.

## Persistent order cursor improvements

Current `next_live` repeatedly calls `persistent_order::get` from the root for each ordinal, so a full traversal is approximately:

```text
O(orderLen * orderDepth)
```

even without tombstones.

Map source documentation currently describes O(n)-total traversal intent.

A stronger cursor should retain order-trie path state:

```text
PersistentOrderCursor
  root
  depth
  path[depth]
  leaf
  leafSlot
  ordinal
```

Then full traversal is O(order nodes + orderLen), effectively O(orderLen).

This generic cursor can serve:

- MapIter;
- SetIter;
- callback-free conversion;
- digest scans;
- Bag/Bijection snapshot replacement if their representation converges.

Do not add collection-specific `rawNext` primitives.

## Map / Set iterator allocation

Each MapIter next currently materializes:

- labeled tuple entry;
- Option::Some wrapper representation.

The tuple is source-visible and cannot simply disappear.

Compiler scalar replacement may eliminate it when consumer immediately projects:

```telos
while let Some(entry) = map.iter.next {
  use(entry.key)
  use(entry.value)
}
```

This is a product-optimizer consumer, not a Map-specific native tuple bypass.

Key/value projection cursors can also inline the MapIter next + projection sequence.

## Bulk Map source methods

### Current persistent path

`Map.settingAll` repeatedly performs persistent `setting`.

Correct, but large input path-copies on each entry.

### Correctness-first fast builder

Conceptual optimized algorithm:

```text
builder = MutMap.rawFromMap(self)
for entry in source:
  builder.insert(entry.value, for: entry.key)
return builder.freeze
```

Semantic checks before enabling generally:

- resulting Map egal/value semantics match repeated setting;
- first representative and encounter order preserved;
- all-no-op input does not create an observably different value;
- allocation/resource failure behavior is acceptable;
- stable Hash evidence is preserved across conversion;
- callbacks occur in the same per-entry order.

Because Map is an opaque Value whose === is structural rather than allocation identity, target reallocation is potentially unobservable apart from resource effects. Verify this formally before promotion.

### Adaptive threshold

For tiny sources, repeated path-copy can be cheaper than thaw/build/freeze.

Use measured cardinality:

```text
source exact/upper bound <= small threshold -> persistent loop
large/unknown bounded source -> mutable builder
```

Do not hard-code threshold into public semantics.

## Mutable map source hot paths

### setAll

Already uses one native insert per source item. Good baseline.

Improvements come from:

- allocation-free bucket probing;
- source cardinality reservation;
- compiler cursor devirtualization.

### merge(resolving:)

Current duplicate path does:

1. get;
2. user combine callback;
3. insert.

That can hash/compare the same key twice.

Do not fuse by silently eliminating one Hash/KeyEq callback unless those callback counts are semantically non-observable.

Potential future solution is a retained internal lookup transaction/probe token, but only if it can:

- survive the combine callback safely;
- detect structural mutation/reentrancy;
- preserve DispatchWorld/evidence identity;
- remain internal and non-forgeable.

This is lower priority than the allocation-free probe work.

## Hash evidence stability

See `hash-evidence-runtime.md`.

Do not cache final Map/Set hash digests or devirtualize key callbacks until the lifetime of Hash/KeyEq evidence is explicit across DispatchWorld publication.

## Mutable capacity/reservation

Mutable hash-backed builders benefit from exact/upper-bound source cardinality.

Potential internal mechanics:

```text
MapObject::try_reserve(additionalEntries)
index HashMap reserve
entries Vec reserve
```

Use compiler/private cardinality plans or internal constructor hints first.

A public `withCapacity` / `reserve` API can be considered separately if it has developer-facing value. Capacity is never collection identity.

## Failure atomicity

Mechanical optimization cannot weaken the existing preflight/commit split.

Especially:

- all user hash/equality callbacks before persistent commit;
- mutable structural mutation rejected during reentrant key callbacks;
- allocation that can fail recoverably should happen before irreversible mutation;
- mutation version advances only after successful observable change.

## Performance probes

### Lookup

Key distributions:

- no collision;
- 2-way collision;
- 8-way collision;
- 64-way adversarial collision;
- numeric SameValueZero;
- user Hash/KeyEq.

Measure:

- allocations/lookup;
- hash sends;
- equality sends;
- bucket/collision copied bytes;
- wall time.

### Persistent churn

Workload:

```text
insert N
repeat R:
  remove oldest/live key
  insert new key
iterate
```

Measure by tombstone ratio.

### Bulk build

Compare:

- repeated Map.setting;
- MutMap builder + freeze;
- callback-free cached-hash builder where applicable.

N:

```text
0,1,4,8,16,64,1k,10k,100k
```

### Hash digest

Compare temporary entry Vec versus direct order cursor.

## Implementation order

1. exact-bit Upsert::Unchanged;
2. mutable bucket allocation removal;
3. persistent collision callback snapshot removal;
4. direct digest cursor;
5. generic PersistentOrderCursor;
6. callback-free PersistentKeyedBuilder;
7. mutable/persistent conversion without O(n) temp Vec;
8. tombstone/churn probe;
9. compaction only if probe justifies;
10. adaptive bulk construction;
11. compiler product/cursor/cardinality specialization.

## Hard stops

Do not:

- add public raw bucket/slot APIs;
- move Map equality/merge policy into Rust;
- rerun hash callbacks during callback-free conversion;
- compact old persistent roots in place;
- change encounter order during compaction;
- use latest-world Hash behavior against historical cached hashes without resolving evidence lifetime;
- make collision optimization depend on unsafe heap references across callbacks.
