# P06 — IndexedDict / OrderedSet incremental position-index repair

- Status: PROPOSED
- Subsystem: native storage mechanics behind existing collection selectors.
- Hypothesis: in-place Vec mutation + incremental slot repair removes substantial allocator/index-rebuild cost for positional operations.
- Baseline: current clone entries + build_index implementation.
- Candidate: PositionIndex repair helper with pre-reserved destination buckets.

## Workloads

Collections: IndexedDict, OrderedSet.

Sizes: 8,64,1k,10k,100k where practical.

Operations:

- insert front/middle/back;
- remove front/middle/back;
- move first->last, last->first, middle-near, identity;
- OrderedSet replaceAt same-hash and changed-hash;
- lookup/indexOf after mutation.

Hash distributions:

- normal Int hashes;
- deliberate high-collision user keys.

## Metrics

- ns/op;
- allocations/op;
- temporary bytes;
- cached positions repaired;
- hash/equality callbacks/op;
- lookup regression.

## Required semantic result

Candidate must not run additional user Hash/Eq callbacks during numeric index repair.

## Acceptance

Prefer this representation-preserving fix before any stable-ID/order-tree redesign.
