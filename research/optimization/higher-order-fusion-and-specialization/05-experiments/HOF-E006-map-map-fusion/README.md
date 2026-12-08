# HOF-E006 — lazy map/map/fold Vector baseline

State: fixture prepared; not executed because no provenance-qualified current executable is available.

## Purpose

Measure the current abstraction cost of two lazy map adapters plus fold over an immutable canonical Vector source.

This experiment is intentionally simpler than filter because every source element yields exactly one downstream element.

## Pair

Pipeline:

```telos
values.iter
  .map |x| { x + 1 }
  .map |x| { x * 2 }
  .fold(initial: 0, using: |acc, x| { acc + x })
```

Control:

an explicit index loop over the same Vector performing the same arithmetic.

Expected result for 1..16 is 304.

## Structural questions

- how many Block/Closure materializations are created for the two mappers and fold callback?
- how many adapter objects are allocated?
- how many source/adapter next activations execute?
- how much Option protocol work remains?
- how many callback frames are entered?
- what is the total heap-allocation delta versus direct indexed traversal?

The direct control intentionally represents the eventual source-specific zero-abstraction target. A later intermediate control can retain VectorIter.next while removing adapters to isolate source protocol cost.

## Legality

Vector is immutable, so source mutation cannot change future elements. Callback effects still require exact order and count preservation.

No timing claim is permitted until a counters-off matching release binary is available.
