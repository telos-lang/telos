# GHC foldr/build fusion

## Core representation

A producer is exposed through a rank-2 builder:

```haskell
build :: (forall b. (a -> b -> b) -> b -> b) -> [a]
```

and consumers through foldr. The central rule is conceptually:

```text
foldr k z (build g) -> g k z
```

so the intermediate list does not need to be constructed.

The builder type constrains producers to a representation-parametric contract. Fusion is authorized by this library/compiler contract, not by arbitrary source names.

## Map and filter

GHC.Internal.Base rewrites saturated map calls early to fold/build through mapFB. It carries a mapFB composition rule and a late mapList fallback that reconstructs ordinary map if fusion failed.

GHC.Internal.List applies the same pattern to filter through filterFB. Its composition rule deliberately preserves predicate order; the source comment records that reversing the order caused a real correctness bug.

## Telos implications

Transferable principles:
- canonical producer/consumer contracts;
- optimistic internal lowering;
- phase-controlled composition;
- canonical fallback when fusion fails;
- downstream general optimization removes administrative representation.

This does not authorize eager Telos collection deforestation: Haskell and Telos expose different effect/evaluation semantics.
