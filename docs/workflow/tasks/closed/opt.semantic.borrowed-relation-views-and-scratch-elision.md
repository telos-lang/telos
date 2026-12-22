---
ticket_code: T0119
---

# opt.semantic.borrowed-relation-views-and-scratch-elision — Remove canonical TypeData clones and proportional scratch from relation traversal

Priority: **P0**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)**  
Parent: [opt.compile.inference-and-proof-work](../open/opt.compile.inference-and-proof-work.md)  
Primary source: `telos-semantic/src/types/relation.rs`  
Related: `types/store.rs`  
Depends on opt.runtime.allocation-and-memory-observability; integrates with opt.semantic.relation-context-memoization.

## Verified source anchors

- recursive relation dispatch executes `store.get(sub).clone()` and `store.get(sup).clone()`;
- `OrderedProduct::of` collects positional and labeled tuple elements into separate `Vec<&TupleTypeElement>`;
- `ordered_lane_obligations` returns `Vec<(TypeId, TypeId)>`;
- `check_ordered_product_subtype` merges lane obligations into another Vec before recursive checking.

For large tuple/pack structures, shape checking allocates before relation work begins.

## Constraint

The clone is partly a Rust borrowing workaround: recursion may need `&mut TypeStore` for normalization/interning. Any replacement must be memory-safe and must not retain a borrowed arena slice across a mutation that can invalidate it.

## Stage A — classify clone sites

For every clone in relation code record:

- scalar/copy-like;
- Arc/shared;
- label/small metadata;
- recursive heap payload;
- diagnostic-only.

Only recursive heap payload clones are P0.

## Stage B — compact branch views

Preferred pattern:

```text
borrow node briefly
  -> copy enum tag + canonical child IDs + compact flags
drop borrow
recurse/mutate store
```

For small fixed metadata, an owned branch descriptor is fine.

For large arrays, investigate:

- stable immutable backing owned by frozen/persistent store;
- arena range/handle re-borrowed between recursive calls;
- two-pass index iteration that borrows one child at a time.

Avoid replacing one deep clone with an unconditional `to_vec()` of all children.

## Stage C — ordered-product streaming

Replace:

```text
filter into positional Vec
filter into labeled Vec
build lane obligation Vec
merge into global obligation Vec
iterate
```

with lane cursors/state machines that:

1. validate shape;
2. yield one `(sub_ty, sup_ty)` at a time;
3. immediately feed the RelationReducer;
4. stop early on decisive refutation/terminal.

A two-pass shape-first + relation-second implementation is acceptable if it preserves the existing rule that shape refutation is decisive before element relation execution.

## Stage D — scratch reuse

Any unavoidable visited/temporary structures should live in `RelationContext` and be cleared/reused, not allocated per nested helper.

## Tests

- 1k tuple with no labels;
- 1k mixed labeled/positional tuple;
- typed/unconstrained remainders;
- large pack;
- early shape mismatch proves no element relation executes;
- early element failure preserves deterministic failure;
- recursive/projection cases;
- allocation counters for operand node clones and obligation elements.

## Closure

- no full recursive TypeData clone solely for variant dispatch on the hot recursive path;
- no full obligation vector for ordered-product relation;
- shape semantics and deterministic reducer behavior unchanged;
- allocation/copy counters materially reduced.

## Next-wave execution linkage (2026-12-05)

Residual implementation/qualification: [opt.semantic.definitive-relation-scope](opt.semantic.definitive-relation-scope.md). Preserve existing verified foundations and original authority/resource contracts. This linkage is planning only, not new production implementation or performance evidence.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)
