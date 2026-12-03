# SCO-004 — Traverse canonical relation operands without cloning recursive TypeData

Priority: **P0**  
State: **OPEN / source-confirmed**  
Parent: OPT-006  
Primary source: `telos-semantic/src/types/relation.rs`  
Related source: `telos-semantic/src/types/store.rs`  
Depends on: SCO-014; coordinate with SCO-003.

## Problem

Recursive relation checking currently obtains operand data using patterns equivalent to:

```rust
let sub_data = store.get(sub).clone();
let sup_data = store.get(sup).clone();
```

This avoids borrow conflicts when recursion needs mutable access to the store, but it can clone heap-backed structural payloads such as boxed arrays in unions, intersections, tuples, callables, applications, packs and families.

The relation code also materializes temporary structures such as tuple/pack lanes and obligation vectors before recursing.

Canonicalization should allow the checker to traverse shared structure cheaply. Repeatedly cloning canonical trees defeats that benefit.

## Design constraint: Rust borrowing

The solution must allow recursive calls that may intern/materialize types through a mutable `TypeStore` without holding a long-lived immutable borrow into the store arena.

Do not solve this by unsafe raw pointers unless a simpler ownership-safe design is proven impossible.

## Recommended implementation pattern

Use **borrow briefly, copy canonical child IDs/compact metadata, release borrow, recurse**.

For example, instead of cloning an entire union payload:

```rust
let members = match store.get(id) {
    TypeData::Union(xs) => xs.iter().copied().collect::<SmallVec<_>>(),
    ...
};
// borrow is over
for member in members { recurse(store, member, ...) }
```

But the final design should avoid even this child copy when possible. Prefer variant-specific store accessors that can return compact owned descriptors containing only scalar IDs/flags, not cloned nested heap objects.

Examples:

```rust
enum RelationTypeView {
    Nominal { declaration: DeclarationId, args: SmallVec<[StaticArgument; 4]> },
    Union(TypeSliceHandle),
    Tuple(TupleSliceHandle),
    ...
}
```

A handle can be an arena index/range that is re-borrowed between recursive calls if store mutation does not invalidate the frozen/persistent backing. Prove this before using it.

## Phase 1 — remove obviously avoidable full node clones

Audit all `.clone()` in `relation.rs` and classify:

- scalar/cheap identity clone;
- Arc clone;
- recursive heap clone;
- diagnostic-only clone.

Replace recursive heap clones first.

## Phase 2 — obligation streaming

Current tuple/pack comparison should not require:

```text
build source lane
build target lane
build Vec<(TypeId, TypeId)> obligations
iterate obligations
```

Prefer an iterator/state-machine that produces one pair at a time and immediately checks it.

If variadic pack logic requires lookahead, use a small stack-local state object rather than vectors proportional to tuple length.

## Phase 3 — reusable scratch

Any temporary sets/vectors that remain necessary should live in `RelationContext` from SCO-003 and be cleared/reused. Avoid allocating a fresh container per nested relation.

## Invariants

- recursion/fixpoint behavior unchanged;
- relation operand order unchanged;
- deterministic first-failure behavior preserved where specified;
- mutable interning/materialization remains legal;
- no borrowed slice may outlive a store mutation unless the backing-store stability is explicitly guaranteed;
- no hidden `to_vec`/`into_boxed_slice` replacement simply moves the allocation elsewhere.

## Tests

Add allocation-sensitive structural tests where possible:

- 1,000-member union relation;
- deep nested intersection with shared nodes;
- 1,000-element tuple;
- fixed + variadic pack relation;
- labeled pack relation;
- callable parameter variance;
- recursive family/projection cases.

Use counters for relation node clones/scratch allocations if exact allocator attribution is too expensive for unit tests.

## Acceptance

- hot recursive relation path no longer clones full `TypeData` operands merely to dispatch on variants;
- ordered tuple/pack relation does not build a full obligation vector;
- repeated relation fixture shows lower allocation count/bytes;
- relation steps and semantic outcomes remain identical or lower only because SCO-003 memoization removes duplicates;
- no unsafe lifetime shortcut unless separately reviewed/documented.

## Non-goals

- changing canonical TypeStore layout;
- changing tuple/pack semantics;
- implementing relation memoization itself;
- session-global caching.
