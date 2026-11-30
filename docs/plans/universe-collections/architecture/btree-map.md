# BTreeMap reference architecture

## Purpose

This file defines the implementation shape implementers should converge on after the ordering and storage checkpoints close. It is architecture, not normative language specification.

## Public family

Target surface:

```telos
export class BTreeMap<K |= Ord, V> is Value { ... }
export class MutBTreeMap<K |= Ord, V> is Object { ... }

export class BTreeSet<T |= Ord> is Value { ... }
export class MutBTreeSet<T |= Ord> is Object { ... }
```

Whether these declarations are `native class`, source classes with internal native storage helpers, or a mixed facade is a representation choice. The goal is that balancing/search policy remain Telos source.

## Semantic key relation

For BTreeMap, `Ordering::Equal` under the map's retained ordering evidence defines duplicate-key membership.

Default representative policy:

- inserting a key into an absent equivalence class stores that key;
- inserting an Equal key preserves the already stored key representative;
- only the mapped value is replaced;
- removing then reinserting may establish a new representative.

This parallels current hash Map's first-representative rule and avoids key identity changing on value replacement.

## Node model

Use a multiway tree with a fixed implementation-level maximum occupancy.

Conceptual shape:

```text
Node
  count
  keys[0 .. count)
  values[0 .. count)
  children[0 .. count+1)   // absent for leaf
  leaf?
```

Do not encode this literally as four public collections. The final storage layout may interleave entries, separate keys/values, tag leaf/internal nodes differently, or specialize sets.

### Initial degree experiments

Evaluate maximum-key capacities approximately in this family:

- 7
- 15
- 31
- 63

This corresponds to progressively wider nodes. Do not assume 31 is optimal merely because 32-way structures already exist elsewhere in the runtime.

The structural model under `scripts/model_btree.py` estimates height/split/comparison tradeoffs. Runtime selection requires Telos benchmarks.

## Search within a node

The source implementation should isolate one helper:

```text
searchNode(node, key) -> Found(index) | Child(index)
```

This enables policy changes without rewriting balancing.

Candidate policies:

1. linear scan;
2. binary search;
3. hybrid: linear below a threshold, binary otherwise.

Comparison callback cost may dominate branch count, making binary search attractive earlier than in a low-level C implementation. Conversely, very small nodes can favor linear loops and simpler bytecode.

Measure.

## Persistent insertion

Persistent `setting(value, for: key)` uses top-down or bottom-up path copying.

Preferred reference algorithm:

1. descend to the target leaf using retained ordering evidence;
2. record the path;
3. replace in-place *conceptually* if Equal, but create a new immutable leaf/storage value;
4. on overflow, split the node:
   - choose median;
   - create left/right nodes;
   - promote median key/value;
5. walk back up, rebuilding only nodes on the path;
6. split root if needed;
7. return receiver directly on a proven semantic no-op where allowed.

Published nodes are immutable. Unchanged siblings/subtrees are shared.

The reference algorithm may initially be recursive if that gives clearer correctness. Iterative/path-stack form is preferable once stack/temporary cost is measured.

## Mutable insertion

`MutBTreeMap.insert(value, for: key)` uses the same search/split policy but mutates unique node storage.

Preferred implementation strategy:

- split full children on descent (top-down insertion) so the insertion target is non-full;
- avoid allocation except when a split or root growth requires a new node;
- return previous value as `Option<V>`;
- preserve existing key representative on Equal;
- advance mutation version only when observable map contents change.

Share helper logic with persistent insertion where source abstractions allow it without making the hot path generic/indirect enough to erase gains.

## Persistent deletion

Deletion is the hardest correctness surface. Use a textbook invariant-driven algorithm rather than deferred tombstones.

Before descending into a minimally occupied child, rebalance so the child has enough entries:

- borrow from left sibling;
- borrow from right sibling;
- otherwise merge with a sibling and a parent separator.

For a key found in an internal node:

- replace with predecessor if left child can lend;
- else successor if right can lend;
- else merge children and continue.

Persistent form path-copies every modified node/sibling. Mutable form performs equivalent slot moves in place.

Root collapse is mandatory when the root becomes empty with one child.

## Iteration

Do not repeatedly call root search.

Iterator state:

```text
stack: path frames
current node/index
expected mutation version   // mutable variant
exhausted
```

A frame needs enough information to resume the in-order traversal after a child returns.

Properties:

- O(height) iterator memory;
- O(n) total node-entry visits;
- no Array/List snapshot;
- persistent iterator requires no mutation checking;
- mutable iterator follows the ratified mutation-version contract;
- once exhausted, preferred alignment with MutMap is to remain exhausted without later mutation checks.

The exact exhausted behavior should be specified before tests lock it in.

## Lower/upper bound

`lowerBound(key)` should return the first entry whose key is not less than the query.

`upperBound(key)` should return the first entry whose key is greater than the query.

Implementation performs one root-to-leaf search while retaining the best candidate path. Range iteration initializes its path stack from a lower-bound search and then walks in order.

## Range iteration

Avoid B+ leaf links initially.

Range traversal:

1. locate lower boundary in O(log n);
2. initialize the same in-order iterator stack at that position;
3. stop as soon as upper boundary comparison fails.

Complexity: O(log n + k) comparisons/visits modulo in-node search cost.

## Bulk construction

Two construction modes:

### Arbitrary input

Use a mutable builder/tree and freeze at the end. This avoids persistent path-copy allocation for every input entry.

### Proven sorted input

Provide an internal builder that fills nodes bottom-up or uses right-spine append.

Requirements:

- validate strict monotonic/equal-key rules as needed;
- define duplicate handling consistently;
- never trust an “already sorted” claim without the API making that proof explicit.

Public API spelling is deferred.

## BTreeSet

Preferred architecture: share the exact node/search/balance engine.

Possible representation strategies:

1. internal `Entry<K,V>` generalized over payload and specialize set payload away;
2. map with `Unit` values plus compiler/representation optimization;
3. shared node kernel with separate set node layout.

Start with the simplest source-sharing mechanism; measure whether Unit values cost material space/time before adding representation specialization.

## Complexity targets

Let `B` be maximum entries per node and `h = O(log_B n)`.

| Operation | Target |
| --- | --- |
| get/contains | O(h * node-search) |
| persistent setting/removing | O(h) nodes copied, plus bounded node storage work |
| mutable insert/remove | O(h), allocation mostly on split/root changes |
| first/last | O(h) |
| lower/upper bound | O(h * node-search) |
| full iteration | O(n) |
| range iteration | O(log n + k) |
| size | O(1) |

## Representation experiments after correctness

Only after the reference implementation passes differential tests:

- interleaved `Entry<K,V>` versus separate key/value storage;
- leaf/internal specialized node shapes;
- 7/15/31/63 maximum keys;
- linear/binary/hybrid node search;
- inline small-map representation;
- B+ tree alternative for scan-heavy workloads;
- frozen-storage transfer from mutable builder;
- set payload erasure.

Each experiment gets an independent measurement result.
