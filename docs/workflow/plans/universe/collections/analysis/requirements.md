# Requirements analysis

## Collection families

The [public contract](../collections/api.md) defines the families selected
for this plan. A client imports them from `universe.collection`. The
implementation must preserve the existing names and literal rules and
work without extending the implicit prelude.

1. Separate value updates, mutable edits and immutable snapshots. Define
   order, empty behavior, construction, cursor lifetime and edit cost for
   every pair. The first input must remain the first item produced by
   `collect` for an ordinary sequence, including a stack.
2. Implement FIFO and LIFO using the existing sequence primitives, with
   no shifting on ordinary dequeue, no pre-scan of one-shot input and no
   exposed writable backing storage.
3. Make rejection and overwrite distinct operations on bounded storage.
   Treat optional payloads independently of the empty marker.
4. Share the tree, heap, dense storage and key-evidence mechanisms wherever
   their guarantees coincide. Use a separate comparison capability for
   long-lived ordered structures. Every edit that can invoke a callback
   needs a documented publication point.
5. Verify the [focused examples and model cases](../verification/test-matrix.md)
   before measuring. Record source, artifact and runtime evidence separately.

## Sorted collection acceptance

The first implementation program is successful when Telos has a production-quality sorted-map/set family whose balancing and navigation algorithms are written in Telos, whose low-level assistance is reusable outside the family, whose behavior is fully specified, and whose performance is measured against both current Telos collections and an appropriate native reference.

The minimum acceptance surface is:

- persistent `BTreeMap<K |= Ord,V>`;
- mutable `MutBTreeMap<K |= Ord,V>`;
- persistent/mutable set peers sharing the same balancing kernel;
- logarithmic point lookup, insertion, replacement, removal;
- ordered iteration with O(n) total element visits and O(height) iterator state;
- lower-bound and upper-bound navigation;
- range traversal without materializing the whole map;
- persistent updates with structural sharing;
- fail-fast mutable iteration or another explicitly ratified mutation contract;
- differential/property tests against a simple model;
- performance evidence with allocation, comparison, dispatch, and wall-time measurements;
- no BTree-specific runtime primitive unless a measured result proves a generic primitive insufficient.

## Semantic ownership

| Fact | Owner |
| --- | --- |
| `Ord` laws and `<=>` semantics | language spec / semantic layer |
| stable ordering evidence for stored tree | must be ratified; semantic/runtime compatibility boundary |
| public collection API and collection laws | Universe + normative collection spec |
| balancing/search algorithm | Universe Telos source |
| node representation policy | Universe internal architecture |
| fixed/contiguous storage mechanics | reusable Universe/native + heap layer |
| GC tracing and write barriers | VM/heap |
| bounds-check elimination | compiler under proof |
| devirtualization / specialized invocation | compiler + dispatch proof products |
| public generic evidence | semantic layer; runtime consumes canonical evidence |
| benchmarking methodology | `docs/perf` protocol |
| test discovery/execution | test infrastructure, not ad-hoc scripts |

## Core invariants

### Ordering

1. Every stored key is ordered using one coherent total-order relation.
2. `Ordering::Unordered` is not admissible for `Ord`.
3. `Ordering::Equal` is the duplicate-key relation for BTreeMap.
4. A lookup performed after construction must use a relation compatible with the relation that established the tree shape.
5. Replacement of an equal key preserves the canonical stored-key representative unless the public spec deliberately chooses otherwise. Preferred alignment with hash Map: preserve the first representative.
6. Iteration yields strictly increasing key-equivalence classes.

### Tree structure

For a chosen maximum node capacity `M` and minimum occupancy `m`:

- keys within a node are strictly sorted;
- an internal node with `k` keys has `k + 1` live children;
- child ranges partition the node's key domain;
- non-root nodes satisfy minimum occupancy;
- root has separate occupancy rules;
- all leaves have equal depth;
- size equals the number of live key classes;
- updates never publish a partially rebalanced tree.

Exact `M/m` remain implementation parameters.

### Persistence

- published persistent nodes are immutable;
- old map values remain observably unchanged after updates;
- unchanged subtrees may be shared;
- no mutable alias can reach shared persistent storage;
- a semantic no-op may return the original map instance/value representation;
- map equality/hash semantics, if supplied, cannot depend on tree shape.

### Mutation

- mutable operations update the receiver in place;
- insertion of a duplicate key replaces only the value and preserves the stored key representative unless specified otherwise;
- mutation-version behavior is monotonic and explicitly defined;
- iterators never silently observe structurally inconsistent state.

### Representation

- public semantics do not expose node degree, tree height, node shape, split policy, or storage object identity;
- optimizations may change representation without changing collection behavior;
- no source-visible guarantee depends on Rust `Vec`, host pointers, or a BTree-specific heap kind.

## Developer-experience requirements

The map should feel like a sorted peer of existing `Map`, not a specialist data structure:

- construction uses familiar generic syntax;
- `get`, indexing, `containsKey`, `setting`/`removing` align with existing Map where semantics match;
- sorted-specific APIs use clear names: `firstEntry`, `lastEntry`, `lowerBound`, `upperBound`, `entries(in:)` or a ratified equivalent;
- `Collect` support exists;
- mutable and persistent conversion paths are explicit and cheap where possible;
- diagnostic errors point to missing `Ord` evidence rather than a runtime comparator failure;
- ordinary users do not choose B-tree degree.

## Performance requirements

Do not encode arbitrary target percentages before a baseline exists. Require instead:

1. no avoidable O(n) operation on the hot point-lookup/update path;
2. no whole-map snapshot allocation for iteration/range traversal;
3. node search performs only O(log M) or measured-small-M comparisons;
4. persistent update allocates O(height) nodes/storage blocks;
5. mutable update normally allocates only on split/root growth;
6. bulk construction has a path that avoids O(n log n) repeated insertion when sorted/validated input is available;
7. abstraction costs are observable through counters/profiles so compiler/VM assistance can be justified;
8. each optimization must preserve or improve at least the workload it targets without unacceptable regressions elsewhere.

## Non-goals

- concurrent maps;
- lock-free mutation;
- on-disk trees;
- database page management;
- custom allocators in the first implementation;
- SIMD search before scalar baselines;
- comparator-parameterized public type in checkpoint 1;
- order-statistics augmentation;
- automatic replacement of hash Map based on workload;
- language-level symbolic arithmetic extensions solely for node capacities.

## Principal failure modes

### F1 — native escape hatch becomes the architecture

A native BTree implementation can look fast quickly but teaches Telos nothing and duplicates semantic policy in Rust.

**Guard:** native reference code is benchmark/reference-only unless a separately approved plan says otherwise.

### F2 — mutable storage leaks into persistent values

Using `Buffer`, `Array`, or `List` directly inside shared nodes can produce aliasing bugs.

**Guard:** persistent publication requires immutable/sealed storage or a proven ownership transfer.

### F3 — live `Ord` invalidates tree invariants

A later method publication changes `<=>`.

**Guard:** C01 blocks production implementation until ordering-evidence lifetime is decided.

### F4 — degree becomes public accidental ABI

Generic node-capacity parameters leak into map type identity or reflection.

**Guard:** capacity stays internal.

### F5 — “optimization” changes key representative behavior

Duplicate insertion stores the new equal key rather than preserving the first representative.

**Guard:** differential tests use distinct-but-equal keys.

### F6 — range iteration degrades to repeated root search

Calling `lowerBound` or `get` per yielded element gives O(n log n).

**Guard:** iterator carries a traversal stack and visits edges amortized O(1) per element.

### F7 — callback/comparison counts explode

Source abstractions repeatedly dispatch `<=>` during split/merge operations.

**Guard:** count comparisons and dispatches separately from wall time.

### F8 — compiler optimization relies on unsound world assumptions

Inlining/devirtualization ignores DispatchWorld guards.

**Guard:** reuse canonical proof/world mechanisms; no collection-specific bypass.

## Escalation criteria

Stop and amend the plan if:

- ordering stability requires a language-semantic change;
- the storage substrate cannot be made persistent-safe without a new ownership rule;
- a proposed optimizer needs to bypass ordinary dispatch/world compatibility;
- the reference B-tree requires unsupported type-level arithmetic or generic features;
- benchmark evidence suggests the chosen representation is pathologically mismatched with Telos's VM;
- a new native primitive would encode collection policy rather than mechanical storage work.
