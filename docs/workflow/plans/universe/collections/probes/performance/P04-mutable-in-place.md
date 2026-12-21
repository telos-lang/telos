# P04 — in-place MutBTreeMap specialization

- Status: PROPOSED
- Subsystem: C04 reference mutable wrapper versus C05 in-place mutable nodes.
- Hypothesis: exclusive mutable nodes reduce update allocations/copying materially while preserving lookup/iteration performance.

## Baseline

`MutBTreeMap` correctness implementation containing one persistent BTreeMap root and replacing it on update.

## Candidate

Fully mutable 31-key nodes from `source/experimental/mutable_btree_node.telos`, using top-down split-before-descent and top-down deletion repair.

## Workloads

- insert 0 -> N ascending;
- insert shuffled;
- replace every existing value;
- remove ascending;
- remove shuffled;
- 90% lookup / 10% mutation mixed trace;
- build then freeze;
- thaw then mutate.

## Metrics

- allocations/mutation;
- entries moved/mutation;
- ns/mutation;
- freeze time;
- thaw time;
- GC pressure;
- lookup and full-iteration regression.

## Correctness gate

Run identical traces against both mutable implementations and compare:

- returned previous values;
- mutation-version events;
- ordered iteration;
- bounds/ranges;
- freeze result;
- errors;
- structural invariant validator after every sampled mutation.

## Acceptance

In-place specialization must demonstrate material update benefit. If the persistent-root wrapper is already sufficient for expected workloads, retain the simpler architecture.
