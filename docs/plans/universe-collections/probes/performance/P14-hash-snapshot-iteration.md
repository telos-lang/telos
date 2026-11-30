# P14 — persistent-hash snapshot iteration cost

- Status: PROPOSED
- Subsystem: Bag/Bijection persistent native storage + source iteration/algebra.
- Hypothesis: `rawKeys -> Array` snapshot allocation is either negligible beside source callbacks or large enough to justify one generic callback-free persistent-hash cursor substrate.

## Types/workloads

### Bag

- full iteration with multiplicity 1;
- full iteration with high multiplicity;
- entries;
- equality;
- hash;
- union/intersection/difference.

### Bijection

- full entry iteration;
- entries materialization;
- equality;
- hash;
- inverse traversal where relevant.

Sizes: 0,1,8,64,1k,10k, optionally 100k.

## Metrics

- snapshot Array allocations;
- snapshot bytes;
- key-collection time;
- total operation time;
- peak/retained memory;
- source callback time/count;
- GC pressure.

## Candidate only if baseline justifies

One generic runtime transient persistent-hash/order cursor that returns stored entries callback-free.

Do not prototype Bag/Bijection-specific raw-next primitives first.

## Decision threshold

If snapshot formation is a small fraction of total cost, retain the simpler current architecture and close this optimization as rejected/inconclusive.
