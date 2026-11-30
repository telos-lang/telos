# Capability matrix

Legend:

- **ready** — can be used directly in the reference implementation;
- **probe** — appears suitable but needs an executable/semantic probe;
- **gap** — missing or unsuitable for the target contract;
- **blocked** — cannot currently be exercised because the active worktree is unstable.

| Capability | Current mechanism | Status | B-tree consequence |
| --- | --- | --- | --- |
| total-order generic bound | `K |= Ord` | ready | public generic contract |
| three-way comparison | `<=>` | ready | node search primitive |
| stable long-lived ordering | DispatchWorld + capability model | gap | must solve before production |
| source recursion | classes/functions | ready | reference tree algorithms |
| immutable product helpers | `data` / products | ready | split results, iterator frames |
| scalar replacement | product optimizer | probe | may erase helper allocation |
| bounded mutable storage | `Buffer<T>` | ready | mutable node prototype |
| runtime fixed mutable storage | `Array<T>` | ready | prototype only |
| immutable exact storage | `Vector<T,N>` | ready | useful for fixed literal probes |
| immutable runtime-sized storage | none ideal | gap | persistent node substrate |
| transfer/seal mutable storage | none observed | gap | important for freeze/build |
| bulk contiguous shift | Rust internals have slice operations; no general Universe surface | gap/probe | split/insert/delete hot path |
| indexed bounds proof/elision | compiler machinery exists, not collection-specific | probe | important for tight loops |
| ordered traversal stack | source classes/products | ready | iterator design |
| mutation versioning | MutMap precedent | ready | mutable iterator contract |
| property testing | `hypothesis` package | ready | model-based verification |
| package tests | `testkit`, `@test` | ready | correctness suite |
| loose-source dev runner | `telos dev run` | blocked | re-run after Family work |
| performance protocol | `docs/perf` | ready | benchmark governance |
| native host reference | Rust std BTreeMap in benchmark harness | ready conceptually | ceiling/reference, not implementation |

## Assistance candidates

### A1 — immutable sealed buffer

A source-visible or internal pair roughly equivalent to:

```telos
internal class NodeBuffer<T> is Object {
  // bounded mutable construction/mutation
  freeze -> FrozenStorage<T>
}

internal class FrozenStorage<T> is Value {
  size -> Int
  at(_ i: Int) -> T
}
```

Names are intentionally provisional.

The important contract is ownership transfer/publication, not the class names.

### A2 — generic bulk slot operations

Examples:

- shift right within initialized prefix;
- shift left;
- copy a contiguous range into another compatible store.

These operations must:

- validate bounds/capacity;
- preserve element order;
- perform correct write barriers/GC rooting;
- be semantics-neutral.

If ordinary source loops are fast enough after compiler work, do not add them.

### A3 — comparison-call specialization

A B-tree may repeatedly invoke the same `Ord<K>` evidence in a tight node search.

Potential optimization:

- semantic layer publishes exact/frozen comparison evidence;
- compiler emits existing specialized invocation machinery when valid;
- runtime guards world compatibility where required.

This is preferable to a “compare BTree key” opcode.

### A4 — bounds-check proof

A source loop often establishes `0 <= i < count <= capacity`. The compiler could remove redundant per-access checks if its existing proof system can express this safely.

Again, general indexed-code optimization is preferred over BTree-specific primitives.

### A5 — allocation elision for transient split products

Before adding anything, probe whether existing product scalar replacement already removes helpers such as:

```telos
data Split<K,V>(promotedKey: K, promotedValue: V, right: Node<K,V>)
```

## Capabilities explicitly not required for checkpoint 1

- symbolic `N + 1` static arithmetic in generic types;
- SIMD vector compare;
- custom allocators;
- pinning;
- unsafe pointers;
- weak references;
- concurrent mutation;
- specialization by concrete user key type at package ABI level.
