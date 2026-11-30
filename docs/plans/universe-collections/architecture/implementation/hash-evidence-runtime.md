# Stable Hash / key-equivalence evidence

## Why this exists

The authoritative Hash specification says a Hash witness carries one stable canonical key relation plus a hash function that agrees with that relation.

Current native keyed collection lookup, however, reaches:

```text
ordered_hash::hash_key
  -> primitive::send_hash
  -> VM::send_dynamic(latest world)

ordered_hash::keys_equal
  -> primitive::send_eq
  -> VM::send_dynamic(latest world)
```

Persistent and mutable keyed representations also cache the hash computed when a key class is admitted.

That combination is sound only if later lookup uses behavior compatible with the evidence under which the cached hash and key class were established.

A collection built in DispatchWorld W1 cannot lawfully keep W1 hashes while querying through an incompatible W2 hash/key relation.

## Relation to WORLD-PROOF-STABLE

This is not a new collection-specific law.

Hash-bounded collection admission is a persistent typed proof dependency:

```text
K |= Hash
```

and that proof is used after construction by every future lookup/update.

WORLD-PROOF-STABLE therefore requires one of the allowed strategies:

1. incompatible Hash/KeyEq behavior publication is rejected;
2. old keyed collections retain a compatible behavior lineage/world;
3. dependent collection state is rebuilt/revalidated before the new world is observable;
4. another compatibility certificate proves the new behavior preserves the exact key partition and hash agreement.

"Call latest-world hash and hope it agrees with cached hashes" is not an allowed strategy.

## Preferred runtime direction

Use retained canonical **key evidence**.

Conceptual source-facing internal capability:

```telos
native class FrozenKeyEvidence<K> is Value {
  internal native Self.capture() -> FrozenKeyEvidence<K>
    where K |= Hash

  internal native admits(_ query: Any) -> Bool
  internal native hash(_ key: K) -> Int
  internal native equivalent(_ stored: K, _ query: Any) -> Bool
}
```

The exact surface can collapse into generic conformance evidence if the existing runtime machinery can express these operations without a new nominal facade.

Do not expose this as a user comparator/hash object merely to make collections work.

## Runtime payload

Conceptual shape:

```text
FrozenKeyEvidenceObject
  world: Arc<DispatchWorld>
  key_type: RuntimeTypeRecipe
  hash_invocation: retained canonical Hash.hash evidence
  key_equivalence:
    NumericSameValueZero
    ProvenEq(invocation)
    ProvenKeyEq(invocation)
  admission/domain evidence
```

The payload must derive from semantic Hash evidence, not selector spelling.

For user-defined Hash where public == is not the canonical key relation, the captured evidence must retain the companion KeyEq behavior selected by the Hash witness.

## Collection ownership

Long-lived hash-keyed state must retain or be able to recover the evidence under which its buckets/key classes were created:

- Map;
- Set;
- MutMap;
- MutSet;
- Bag / MutableBag where canonical Hash evidence is used;
- IndexedDict / OrderedSet after their Hash-bound migration;
- future MultiMap/Identity-independent hash structures.

Possible representation placements:

### A. Evidence stored in each collection object

Straightforward and explicit.

Cost:

- one traced evidence handle/world reference per collection value/root.

Persistent descendants can share the same evidence object.

### B. Evidence stored in exact applied-type/runtime conformance metadata

Only valid if the exact applied Map<K,V> instance can recover the same admitted conformance identity cheaply and unambiguously.

Do not silently reacquire latest evidence.

### C. Publication compatibility alone

Possible in principle under WORLD-PROOF-STABLE, but proving arbitrary replacement hash functions extensionally equivalent is generally difficult.

Use only where behavior identity/finality gives a simple compatibility proof.

## Operation semantics

One lookup/update must use one retained evidence context for:

1. query domain admission;
2. query hash;
3. collision key equivalence.

Nested user sends initiated by a user Hash/KeyEq body remain ordinary sends according to dispatch-world semantics unless separately captured.

## Cached hash law

For an admitted stored representative k:

```text
storedHash(k) == evidence.hash(k)
```

for the evidence retained by that collection lineage.

Every query q considered equivalent to k under that evidence must satisfy:

```text
evidence.hash(q) == storedHash(k)
```

This is HASH-AGREE applied to the retained witness.

## Conversion law

Persistent/mutable conversion may reuse cached hashes without callbacks only when it preserves the **same key evidence**.

Therefore:

```text
Map.thaw / MutMap.rawFromMap
MutMap.freeze
Set <-> MutSet
```

must preserve the retained evidence identity/lineage.

A conversion may not reconstruct the target collection under newly acquired latest-world Hash behavior while copying old cached hashes.

## Map-as-key recursion

Map's conditional Hash conformance is another consumer.

If `Map<K,V>` itself is used as a key, its extensional hash must be stable under the Hash evidence that admitted it.

That means mapped-value Hash evidence used by `Map.hash` must obey the same persistent-proof stability rule. Caching the final digest is valid only if the relevant V evidence is stable for that map value.

Do not add a digest cache before this evidence lifetime is explicit.

## Numeric keys

Numeric SameValueZero key equivalence is runtime intrinsic policy, not ordinary latest-world ==.

Retained key evidence should represent that lane explicitly so numeric lookup does not accidentally route through replaceable public equality.

## Interaction with map optimizations

Safe without resolving this semantic gate:

- avoid temporary bucket Vec allocation;
- avoid collision snapshot allocation;
- exact-bit identical-value persistent upsert no-op;
- remove temporary live-entry Vec in hash scan;
- path-copy/position-index mechanical improvements.

Requires stable evidence closure:

- caching behavior-dependent map hash digests;
- devirtualizing hash/equality sends;
- static pre-hashing across runtime publication boundaries;
- moving keyed values between worlds/evidence lineages without rebuilding.

## Publication tests

Required W1/W2 cases:

1. construct Map in W1;
2. publish a candidate W2 changing Hash.hash;
3. query old map;
4. query a newly constructed W2 map;
5. verify old/new behavior follows the chosen compatibility strategy.

Repeat for:

- KeyEq relation change;
- public == change when Hash lawfully delegates to Eq;
- numeric keys;
- collision-heavy custom keys;
- Map used as a key in an outer Map;
- persistent -> mutable -> persistent conversion.

An incompatible publication must be rejected/version-split/rebuilt before an old typed map silently misses a key it previously admitted.

## Compiler specialization

Once the evidence is explicit, the compiler may specialize:

- final/direct Hash.hash invocation;
- numeric SameValueZero lane;
- final/direct KeyEq;
- collision loops;
- repeated lookup within one operation.

Specialization is guarded by the retained evidence/world, not current-world selector cache state.

## Acceptance

The hash-keyed collection program is semantically closed when:

- every cached hash is tied to canonical retained evidence;
- conversion preserves evidence;
- W1/W2 publication cannot invalidate old lookups;
- no public hash-map-specific comparator/evidence workaround is added;
- compiler fast paths consume the same evidence as the reference runtime.
