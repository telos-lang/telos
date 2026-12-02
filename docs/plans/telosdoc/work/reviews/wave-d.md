# Wave D WIP review

Status: first authoring pass complete for structural products and core collections.

## 1. Current WIP artifacts

- `wave-d/structural-products.md`
- `wave-d/sequences.md`
- `wave-d/keyed-collections.md`

## 2. Product model now clarified

### Recognized products are not interchangeable

```text
Tuple
  ordered product

Record
  key-addressed unordered product

Pack
  ordered positional/labeled argument lanes
```

All are data/value products, but recognition does not erase their distinct exact types or topology.

### Record order is observation, not identity

The authoritative product specification is clear that Record identity is key-based and independent of source insertion order.

The WIP therefore avoids describing Record as an “insertion-ordered labeled collection” at the type level. `keyAt`/`labelAt` may expose an enumeration order, but that is documented separately from semantic identity.

## 3. Collection choice model now established

```text
List<T>
  mutable identity + grow/shrink

Array<T>
  mutable identity + fixed runtime length

Vector<T,N>
  immutable value + static dimension

Buffer<T>
  mutable bounded construction

Map<K,V> / Set<T>
  persistent immutable keyed values

MutMap<K,V> / MutSet<T>
  mutable identity-bearing keyed peers
```

This selection model should be visible early in generated documentation because developers frequently arrive at these APIs while deciding representation, not while looking up a specific method.

## 4. Keyed collection semantics

The WIP preserves four independent concepts:

```text
key equivalence
  determines lookup and duplicate classes

encounter order
  determines deterministic traversal/rendering

==
  extensional collection equality

===
  exact Value/Object sameness according to the class tower
```

For persistent Map/Set, `==` and hash ignore encounter order while exact sameness may still observe the exact persistent value state according to the accepted Value model.

## 5. Active Wave D blockers

### RESOLVED-D1 — Record logical order versus presentation order

Runtime product shapes maintain canonical sorted `logical_keys` plus a separate `presentation_to_logical` permutation. Equality/hash use logical coordinates, while presentation accessors can preserve source/enumeration order.

The authoritative unordered/key-based Record documentation is therefore supported by the implementation.

### BLOCK-D2 — List iterator mutation semantics

`ListIter` reads current list size and current elements on every `next`, without fail-fast versioning or snapshotting. That appears to make the iterator live under mutation before exhaustion.

Do not promise that behavior publicly until it is ratified; it may be implementation convenience rather than intended semantic contract.

## 6. Additional review questions

### `Array` fixed-capacity versus fixed-length terminology

The source module says “fixed-capacity,” but the visible semantic property is a stable element count with mutable elements. Unless spare capacity is observable, “fixed length” is the clearer public term.

### `Tuple::Element` / `Record::Value`

Both heterogeneous product types expose type projections used by runtime access. Their exact computed type formation should be verified before giving a stronger explanation than “value domain observable through runtime access.”

### Concrete `hash` members

Vector, Tuple, Pack, Record, Set and other values expose inherent `hash` members. Documentation must continue distinguishing that surface from actual generic `Hash` evidence until conditional conformance/derivation is fully reconciled.

### Mutable iterator policies are intentionally different

Do not force one uniform story:

- Buffer explicitly has a live initialized prefix before exhaustion;
- MutMap/MutSet are fail-fast while active;
- List currently appears live;
- Array length is fixed but element replacement may remain observable.

Concrete collection docs should state their own policy.

## 7. Documentation compression

Current Map/Set module comments contain extensive implementation invariants: persistent roots, order-index roots, cached key hashes, callback-free construction, cursor allocation strategy, mutation versions, and reentrant guard behavior.

These are valuable implementation notes but make public API docs difficult to scan.

The staged comments retain only consequences developers can rely on:

- persistence/mutability;
- key-equivalence behavior;
- encounter order;
- representative retention;
- equality/hash semantics;
- fail-fast iteration;
- freeze/clone behavior.

## 8. Strong editorial choices to preserve

- Say `fixed runtime length`, not “fixed capacity,” unless capacity itself is observable.
- State Object/Value semantics for collection roots.
- Keep `at`/`get` differences precise per type; the APIs are not fully uniform.
- Do not conflate Record field enumeration with Record identity.
- Do not conflate keyed lookup equivalence with `==`.
- Do not promise persistent-operation complexity or structural sharing without explicit ratification.

## 9. Next Wave D actions

1. resolve BLOCK-D2 during implementation/spec reconciliation;
2. verify `Tuple::Element`, `Record::Value`, and collection conditional hash evidence;
3. identify the public `ConcurrentMutation` error before adding `@raises` tags;
4. run cross-link and rendering checks;
5. proceed to Wave E concurrency staging.