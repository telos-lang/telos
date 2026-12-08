# HOF-E007 — lazy filter/map/fold Vector baseline

State: Telos fixture prepared; Rust external probe already recorded separately. Telos execution pending a provenance-qualified current executable.

## Purpose

Compare Telos's current lazy FilterIter + MappedIter + fold chain with an explicit direct Vector loop.

This is the first local experiment that distinguishes consumer-passing from a potential Yield/Skip/Done lowering.

## Pipeline

```telos
values.iter
  .filter |x| { x > 8 }
  .map |x| { x * 3 }
  .fold(initial: 0, using: |acc, x| { acc + x })
```

for Vector [1..16].

Expected result is 300.

## Direct control

Index the same Vector in one loop, test `x > 8`, multiply only accepted values, and accumulate.

## Expected semantic trace

For each source element:
1. predicate executes once;
2. mapper executes only when predicate succeeds;
3. reducer executes only for a yielded mapped value.

No callback may execute before terminal consumption.

## Why this matters

Current FilterIter.next loops internally until a match. Consumer-passing lowering would turn the rejection into a direct continue in the terminal loop.

An internal Step lowering would represent rejection as Skip and rely on later case simplification.

Compare both prototypes structurally before choosing an IR.

## Required later controls

- effect trace to prove predicate/map/reducer ordering;
- early-termination terminal;
- callback throw;
- non-local-return negative/unsupported lane;
- fiber-yield callback;
- take(0) before filter/map.

No Telos timing or structural count has yet been recorded.
