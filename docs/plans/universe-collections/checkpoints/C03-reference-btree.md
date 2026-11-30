# C03 — Source BTreeMap reference

## Acceptance objective

Implement a correct persistent BTreeMap whose tree algorithms live in Telos and whose representation uses the C01/C02 contracts.

Performance optimization beyond avoiding obvious asymptotic mistakes is not the goal yet.

## Implementation source

The complete architectural draft is `../source/universe/collection/btree_map.telos`. It is parser-valid against the current Telos grammar and contains the intended node/builder types, binary node search, persistent insertion/split propagation, full top-down deletion, path-stack iteration, lower/upper bounds, range traversal, `Index`, and correctness-first `Collect`.

Use the draft as the implementation skeleton **after** C01/C02 have replaced its `FrozenOrder` and dense-storage facades with accepted canonical implementations. Do not copy it earlier and patch around missing semantics.

Supporting specifications:

- `../architecture/implementation/type-graph.md`;
- `../architecture/implementation/node-layout.md`;
- `../architecture/implementation/deletion.md`;
- `../architecture/implementation/iterator-range.md`;
- `../architecture/implementation/invariants.md`;
- `../architecture/implementation/failure-atomicity.md`.

Proposed focused tests start in `../source/tests/btree_map_test.telos`; expand them with the full verification matrix rather than treating those examples as sufficient coverage.

## Task groups

### C03.T1 — internal node/search layer

Implement:

- leaf/internal representation;
- count/size invariants;
- node search result;
- key/value indexed helpers;
- debug invariant checker available to tests.

### C03.T2 — lookup and boundaries

Implement:

- `get`;
- `containsKey`;
- first/last;
- lower/upper bound.

Verify comparison counts and no full-tree scan.

### C03.T3 — persistent insertion

Implement:

- Equal replacement preserving key representative;
- split;
- root growth;
- path copying;
- no-op replacement behavior if applicable.

### C03.T4 — iteration

Implement path-stack in-order iterator.

Prove:

- sorted order;
- no duplicates;
- no snapshot collection;
- O(height) state.

### C03.T5 — persistent deletion

Implement borrow/merge/internal-key deletion/root collapse.

This task is intentionally after insertion/iteration because deletion has the largest invariant surface.

### C03.T6 — Collect/basic conversions

Use a correctness-first builder. Do not optimize bulk construction yet unless C02 naturally provides it.

## Verification

Run the matrix in `../verification/correctness.md`.

Required differential model:

- small sorted List/Array model for deterministic exhaustive sequences;
- a trusted host/model implementation in Rust tests where cross-language harness support exists;
- property generation using Hypothesis for Telos-level API behavior.

## Exit criteria

All structural invariants and public operations pass model-based verification for persistent behavior. No performance claim is needed to advance.
