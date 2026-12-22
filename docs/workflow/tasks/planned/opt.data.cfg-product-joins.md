---
ticket_code: T0147
---

# opt.data.cfg-product-joins — Keep transparent products virtual across control-flow joins

State: **PLANNED**
Rank: **12 of 26**  
Priority: **P1**  
Estimated effort: **L**  
Expected benefit: **Very high strategic / high in branch-heavy product code**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Represent same-shape transparent product values at branch/match/control-flow joins with leaf destinations instead of materializing a universal whole-product `Value`.

This is the next step from lexical scalar replacement toward partial escape analysis, without requiring a general SSA rewrite.

## Verified current gap

`opt.data.alias-propagation` deliberately rejects branch/phi-like aliases whose incoming virtual roots differ.

`opt.data.lazy-materialization` keeps general product-valued phi/join construction out of its initial scope.

`opt.data.inlined-call-scalarization` specifies one narrow product-result join for inlined return paths, but does not provide a reusable local CFG product join.

## Canonical transformation

Source:

```telos
let money =
  if condition {
    Money(a)
  } else {
    Money(b)
  }

money.minorUnits
```

Avoid:

```text
branch A -> ConstructData Money(a)
branch B -> ConstructData Money(b)
join     -> Value
projection -> GetDataComponent
```

Target:

```text
allocate join leaf region

branch A -> join.leaf0 = a
branch B -> join.leaf0 = b

join -> VirtualProductRef(Money, join leaves)
projection -> join.leaf0
```

## Representation

Use a compiler-owned join destination:

```rust
VirtualProductJoin {
    shape: VirtualShapePlan,
    destination: VirtualProductStorageId,
    predecessors: Box<[JoinPredecessor]>,
}
```

Every reachable predecessor must establish every logical leaf before control reaches the join.

Do not use equal source type alone as proof of physical compatibility. Consume exact product identity/shape facts from `opt.proof.optimization-facts`.

## First implementation scope

Support:

- `if/else` expressions producing the same exact transparent product;
- `match` arms producing the same exact transparent product;
- branch assignment into one already-established mutable virtual product region;
- rank-13 inline product result joins by reusing the same leaf-join primitive.

Initially reject:

- differing exact Data identities;
- differing flattened shapes;
- unknown/dynamic incoming values;
- an incoming opaque/materialized product unless a safe decomposition bridge is explicitly generated;
- joins requiring captured/upvalue leaf ownership not yet supported.

## Materialized incoming bridge

When one rare predecessor produces a canonical materialized value but exact result identity is proven, a legal bridge may:

1. project canonical logical components;
2. write the join leaves;
3. continue virtually.

Do not inspect raw product words when represented components or runtime representation contracts require canonical projection behavior.

Use this only when cost/rarity justifies keeping the post-join region virtual.

## Loop scope

This ticket may provide the reusable join primitive needed by loop headers, but the first acceptance need not implement arbitrary loop SSA.

`opt.data.mutable-local-scalarization` owns the common stable-region loop-carried reassignment case.

Add loop-header product joins only after telemetry shows cases not covered by stable mutable leaf storage.

## Liveness and slot reuse

Join storage must obey ordinary frame/root liveness.

Track:

- leaf count;
- predecessor count;
- live range after join;
- whether caller immediately projects one leaf;
- whether destination can reuse an existing virtual region;
- frame-pressure budget.

For ephemeral post-join projection, permit short-lived join leaves instead of a persistent source binding.

## Interaction with aliases

After a join, immutable aliases may point to the joined `VirtualProductRef`.

Before a join, do not collapse two different semantic values into one alias root merely because shapes match.

## Interaction with lazy materialization

Materialization state is path-sensitive.

If an incoming path has a cached materialized object and another does not, do not treat the cache as initialized after the join unless all incoming paths establish a compatible cache state.

Prefer joining leaves and dropping branch-local materialization state when the continuation is virtual.

## Telemetry

Record:

```text
product_join.candidates
product_join.virtualized
product_join.predecessors
product_join.leaves
product_join.materialized_incoming_bridge
product_join.rejected.<reason>
product_join.peak_live_leaves
```

## Acceptance fixtures

- one-leaf if/else;
- multi-leaf if/else;
- nested Data/Tuple/Record;
- match-arm join;
- early-return predecessor;
- one materialized exact incoming bridge;
- represented component;
- differing exact Data identity -> fallback;
- differing shape -> fallback;
- alias after join;
- whole-value observation after join;
- forced GC;
- source-free artifact execution.

## Non-goals

- whole-program SSA;
- general value numbering;
- mutable identity-bearing object phi nodes;
- arbitrary loop optimization;
- unboxed call ABI;
- optimizing unknown/dynamic joins.

## Finish gate

Close when a reusable leaf-level join can keep eligible transparent products virtual through ordinary branch/match merges and rank-13 inline result joining can use the same representation rather than a one-off mechanism.

## Live source reconciliation — 2026-12-21

Lifecycle **PLANNED**. Existing virtual products and materialization do not establish general CFG product joins. Keep this proposal gated on representation and control-flow proof, including incoming bridges and alias liveness.

Source anchors: `telos-core/src/compiler/lib/product_opt.rs::ActiveVirtualProduct, emit_virtual_materialization`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
