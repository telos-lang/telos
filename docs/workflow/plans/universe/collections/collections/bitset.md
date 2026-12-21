# BitSet plan

## Purpose

Provide compact membership for nonnegative integer indices and validate packed primitive storage.

## Initial surface

- create empty / sized set;
- `contains(index)`;
- insert/remove;
- union/intersection/difference;
- subset tests;
- iteration over set bits;
- `count`.

## Representation

Packed machine-independent integer words selected by the runtime numeric model. Do not expose host word size in public semantics.

## Assistance candidates

General primitive bit operations are acceptable if they benefit all numeric code:

- bit and/or/xor/not;
- shifts;
- count trailing zeros;
- population count.

A native BitSet algorithm is not the preferred architecture.

## Verification

Differential model against `Set<Int>` for bounded domains.

Benchmark both sparse and dense populations; BitSet should not be presented as universally superior to a hash/tree set.
