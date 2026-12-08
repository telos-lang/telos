# GHC CPR Core probe — IASR-R002/R003

**Classification:** observed compiler IR (not runtime benchmark).  
**Compiler:** locally installed GHC 9.14.1, distinct from source study GHC 9.12.2 at 383be28ffdddf65b57b7b111bfc89808b4229ebc.  
**Date:** 2026-12-08. Both compilations completed with Core Lint enabled. No executable or runtime allocation benchmark was run.

Fixture: [IASRProbe.hs](../fixtures/callables/IASRProbe.hs). Raw dumps and .hi/.o files in ignored .artifacts/ghc-source/probe/ and probe/no-cpr/.

## Reproduction

From an isolated temporary directory, copy fixture then run:

```bash
ghc --numeric-version
ghc -O2 -fforce-recomp -c IASRProbe.hs -ddump-cpr-signatures -ddump-simpl -dsuppress-uniques -dsuppress-idinfo -dsuppress-coercions -dsuppress-type-applications -ddump-to-file -dcore-lint
mkdir -p no-cpr
cp IASRProbe.hs no-cpr/
cd no-cpr
ghc -O2 -fno-cpr-anal -fforce-recomp -c IASRProbe.hs -ddump-simpl -dsuppress-uniques -dsuppress-idinfo -dsuppress-coercions -dsuppress-type-applications -ddump-to-file -dcore-lint
```

## Observations

| Symbol | CPR enabled | CPR disabled |
|---|---|---|
| $wpair | Int# -> (# Int#, Int# #); returns arithmetic results | Int# -> P; constructs P |
| consume | case $wpair of unboxed tuple; add leaves | case $wpair of P; add fields |
| $wrecur | Int# -> Int# -> (# Int#, Int# #); recursive direct call, base unboxed tuple | Int# -> Int# -> P; base constructs P |
| consumeRec | consumes unboxed tuple | consumes P |
| lazyPair | $wlazyPair returns (# Int, Int #); error binding passed without forcing | not separately assessed |
| opaquePair | ordinary Int -> P; caller cases on P; no CPR signature | not separately assessed |

CPR signature dump with enabled setting showed constructor tag 1 for pair, recur, lazyPair, consume, consumeRec and consumeOpaque; blank for opaquePair. The tag refers to constructor in each result type, not common type identity. The strict P fields are represented as Int# in emitted Core in this configuration.

Core Lint success validates compiler IR invariants, not runtime semantic equivalence on all inputs. The observed shape verifies structural absence of P construction in the enabled workers and projection-only consumers, not heap allocation counts or machine register assignment. No performance timing was collected.

## Evidence files

Raw dumps are local generated artifacts; reproducible source fixture is tracked separately. Source-level interpretation in [CPR](../01-literature/ghc-constructed-product-result.md) and [worker/wrapper](../01-literature/ghc-worker-wrapper.md).
