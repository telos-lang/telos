# Wave D shadow audit

## Scope

`wave-d/` mirrors structural products and the primary sequence/keyed collection files. `wave-d.patch` is the normalized diff against current production source.

## Source-diff result

Automated patch filtering found:

```text
non-comment source changes: 0
```

The 501-line patch is documentation-only.

That is the desired result: the Record logical/presentation-order concern was already resolved in the runtime, and List mutation visibility remains intentionally unspecified rather than encoded as a new source guarantee.

## Documentation improvements captured

- Tuple is documented as an ordered fixed structural product.
- Record is documented as unordered/key-addressed in semantic identity, while deterministic presentation/enumeration remains a separate observation.
- Pack is documented as positional/labeled argument/decomposition lanes rather than a general collection.
- List/Array/Vector/Buffer are distinguished by mutability, growth, runtime/static dimension, and bounded construction.
- Map/Set use canonical key equivalence rather than ordinary `==` for lookup/duplicate classes.
- persistent Map/Set versus mutable MutMap/MutSet identity semantics are explicit.
- encounter order is separated from extensional equality/hash.
- mutable keyed fail-fast iteration documents `Error` kind `#concurrentMutation` without inventing a nonexistent error class.
- implementation details such as trie roots, mutation counters, cached hashes, storage snapshots, and callback-free bridges are removed from public entry points.

## Intentionally conservative areas

- List mutation visibility during an active iterator is not promised.
- Array element-replacement visibility during iteration is not promoted to a contract.
- concrete inherent `hash` members are not equated with generic `Hash` evidence.
- persistent operation complexity/structural sharing is not promised unless already intentionally part of the API.

## Promotion requirements

1. run Telosdoc declaration-link/render checks;
2. verify the final concrete signatures immediately before promotion;
3. keep mutation-visibility questions unspecified unless separately ratified;
4. refresh the shadow against then-current production source;
5. because this patch is documentation-only, no runtime/compiler source change is required solely to promote Wave D.