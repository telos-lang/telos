# P05 — List splice temporary scalarization

- Status: PROPOSED
- Subsystem: compiler + existing List rawReplaceSlice primitive.
- Hypothesis: most prepend/insert/remove/pop overhead attributable to one-use replacement Lists can be removed without adding native List selectors.
- Baseline: current Telos List methods materializing empty/one-element replacement Lists.
- Candidate: compiler-private Empty/One splice lane + specialized existing primitive implementation.

## Workloads

Sizes: 0,1,8,64,1k,10k.

Operations:

- prepend;
- insert front/middle/back;
- remove front/middle/back;
- popFirst/popLast;
- clear;
- general multi-element replaceSlice negative control.

## Metrics

- allocations/op;
- allocated bytes/op;
- ns/op;
- bytecodes/op;
- rawReplaceSlice calls;
- virtual replacement Lists elided;
- destination Vec moves.

## Correctness controls

- self-replacement using a real List;
- escaping replacement temporary must materialize;
- object-valued element survives GC;
- allocation failure before destination growth leaves receiver unchanged;
- public error/index behavior identical.

## Decision

Accept if allocation count drops predictably and small mutations improve materially without regressing general splice or expanding the primitive floor.
