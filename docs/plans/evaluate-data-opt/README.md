# Evaluate Data optimization

Status: **PLANNING / 26 ranked work items / 21 plan-owned tickets not yet authorized; existing owners retain lifecycle**
Branch snapshot used to seed the workspace: `feat/const-data` @ `5a6818fb6814a84ac621a6ba1797d87e70eea74e`  
Re-audited against local `feat/const-data` HEAD `7c6897a4d76fb8c6d765ec2818030253e88fd699`: 2026-12-07
Created: 2026-12-06

## Mission

This workspace evaluates the next optimization wave for Telos transparent immutable product values, with Data as the primary workload and call/bytecode/runtime/proof work split into independent namespaces when the optimization is not intrinsically a Data concern.

> For transparent immutable products, avoid creating a runtime object until a language-semantic boundary actually requires a universal materialized `Value`. Carry compiler-proven structure through locals, aliases, exact calls, inlined bodies, projections, and results; materialize only on the dynamic, opaque, reflective, or escaping boundary.

This plan **does not reopen LANG005 scalar replacement**. The production product optimizer already virtualizes Data/Tuple/Record/Variant values. The first Data ticket attributes why hot values still materialize, then the plan attacks those boundaries.

## Namespace ownership

| Namespace | Owns |
|---|---|
| `opt.data.*` | transparent product virtualization, materialization, projection, static/compact representation, future collection layout |
| `opt.product.*` | physical storage/layout optimizations shared by Data/Tuple/Record and other transparent products |
| `opt.call.*` | selected activation, exact inlining, callable-capability virtualization, future unboxed product call ABI |
| `opt.bytecode.*` | executable bytecode traffic/fusion independent of Data semantics |
| `opt.runtime.*` | interpreter/runtime service overhead independent of a particular value type |
| `opt.proof.*` | optimization-facing projection of authoritative semantic/physical facts |

## Ranked queue

| Rank | Ticket | Priority | Effort | Benefit | Gate |
|---:|---|---|---|---|---|
| 1 | [`opt.bytecode.scratch-free-hot-lowering`](../../workflow/tasks/closed/opt.bytecode.scratch-free-hot-lowering.md) | P0 | M | Very high | immediate |
| 2 | [`opt.bytecode.store-pop-fusion`](../../workflow/tasks/planned/opt.bytecode.store-pop-fusion.md) | P0 | S–M | High | immediate |
| 3 | [`opt.data.materialization-attribution`](../../workflow/tasks/planned/opt.data.materialization-attribution.md) | P0 | S–M | Enabler / very high leverage | attribution |
| 4 | [`opt.product.arena-inline-payload`](../../workflow/tasks/planned/opt.product.arena-inline-payload.md) | P0–P1 | S–M | High residual / cheap structural win | independent size gate |
| 5 | [`opt.proof.optimization-facts`](../../workflow/tasks/planned/opt.proof.optimization-facts.md) | P0 | M–L | Strategic enabler | wave dependency |
| 6 | [`opt.call.statically-selected-direct-invoke`](../../workflow/tasks/open/opt.call.statically-selected-direct-invoke.md) | P0 | M–L | High | wave dependency |
| 7 | [`opt.call.exact-inline`](../../workflow/tasks/planned/opt.call.exact-inline.md) | P0 | L | Very high | wave dependency |
| 8 | [`opt.call.virtual-callable-capability`](../../workflow/tasks/planned/opt.call.virtual-callable-capability.md) | P0–P1 | L | Very high in pricing | wave dependency |
| 9 | [`opt.data.mutable-local-scalarization`](../../workflow/tasks/planned/opt.data.mutable-local-scalarization.md) | P0–P1 | M–L | Very high in loop-carried Data | required for pricing target |
| 10 | [`opt.data.alias-propagation`](../../workflow/tasks/planned/opt.data.alias-propagation.md) | P1 | M–L | High | wave dependency |
| 11 | [`opt.data.lazy-materialization`](../../workflow/tasks/planned/opt.data.lazy-materialization.md) | P1 | M–L | High | wave dependency |
| 12 | [`opt.data.cfg-product-joins`](../../workflow/tasks/planned/opt.data.cfg-product-joins.md) | P1 | L | Very high strategic | wave dependency |
| 13 | [`opt.data.inlined-call-scalarization`](../../workflow/tasks/planned/opt.data.inlined-call-scalarization.md) | P0–P1 | L–XL | Very high / primary compiler target | integrated wave |
| 14 | [`opt.proof.numeric-range`](../../workflow/tasks/planned/opt.proof.numeric-range.md) | P1–P2 | L | High cross-layer enabler | post-rank-13 profile |
| 15 | [`opt.data.proven-native-slot-layout`](../../workflow/tasks/planned/opt.data.proven-native-slot-layout.md) | P1–P2 | L | High residual memory/allocation | numeric proof |
| 16 | [`opt.product.small-word-arena-storage`](../../workflow/tasks/planned/opt.product.small-word-arena-storage.md) | P1–P2 | M–L | High residual allocation/locality | arena/profile gate |
| 17 | [`opt.call.unboxed-product-abi`](../../workflow/tasks/planned/opt.call.unboxed-product-abi.md) | P2 | XL | Potentially very high | residual exact-call profile |
| 18 | [`opt.data.materialized-nested-flattening`](../../workflow/tasks/planned/opt.data.materialized-nested-flattening.md) | P2 | L–XL | Very high nested memory/locality | residual materialization profile |
| 19 | [`opt.runtime.safepoint-polling-fast-path`](../../workflow/tasks/open/opt.runtime.safepoint-polling-fast-path.md) | P1 | M–L | High global | independent P1 |
| 20 | [`opt.data.component-field-access-specialization`](../../workflow/tasks/open/opt.data.component-field-access-specialization.md) | P1 | M | Medium–high residual | post-rank-13 profile |
| 21 | [`opt.data.static-folding`](../../workflow/tasks/planned/opt.data.static-folding.md) | P1 | M | Medium | post-rank-13 profile |
| 22 | [`opt.data.compact-immutable-values`](../../workflow/tasks/open/opt.data.compact-immutable-values.md) | P2 | L | Medium residual | strict residual gate |
| 23 | [`opt.data.virtual-structural-ops`](../../workflow/tasks/planned/opt.data.virtual-structural-ops.md) | P2 | M–L | Medium–high residual | attribution gate |
| 24 | [`opt.data.virtual-capture`](../../workflow/tasks/planned/opt.data.virtual-capture.md) | P2 | L–XL | High in closure-heavy code | capture attribution |
| 25 | [`opt.runtime.typed-scalar-locals`](../../workflow/tasks/planned/opt.runtime.typed-scalar-locals.md) | P2–P3 | XL | Potentially enormous | deep residual frame-cost gate |
| 26 | [`opt.data.typed-collection-layout`](../../workflow/tasks/planned/opt.data.typed-collection-layout.md) | P3 | XL | Very high in data-heavy collections | separate future project |

## Implementation waves

### Wave A — completed substrate, remaining bytecode work, and attribution
1. `opt.bytecode.scratch-free-hot-lowering` — existing closed/verified substrate; no new ticket
2. `opt.bytecode.store-pop-fusion`
3. `opt.data.materialization-attribution`
4. `opt.product.arena-inline-payload` — independent measured quick win; may run in parallel after the size probe

### Wave B — establish proof and selected-call substrate
5. `opt.proof.optimization-facts`
6. `opt.call.statically-selected-direct-invoke`

### Wave C — expose hot bodies and callable captures
7. `opt.call.exact-inline`
8. `opt.call.virtual-callable-capability`

### Wave D — make the exposed region genuinely product-virtual
9. `opt.data.mutable-local-scalarization`
10. `opt.data.alias-propagation`
11. `opt.data.lazy-materialization`
12. `opt.data.cfg-product-joins`
13. `opt.data.inlined-call-scalarization`

**Stop after rank 13 and re-profile.** This is a hard authorization gate. In particular, the pricing target is not considered achieved if the reassigned `total: Money` accumulator still materializes.

### Wave E — proof-driven residual representation and ABI
14. `opt.proof.numeric-range`
15. `opt.data.proven-native-slot-layout`
16. `opt.product.small-word-arena-storage`
17. `opt.call.unboxed-product-abi`
18. `opt.data.materialized-nested-flattening`

### Wave F — residual runtime/observation boundaries
19. `opt.runtime.safepoint-polling-fast-path` — existing open/partial owner; independent and may be promoted by global profiles
20. `opt.data.component-field-access-specialization` — existing open/partial owner (prepared-access residual)
21. `opt.data.static-folding`
22. `opt.data.compact-immutable-values` — existing open residual representation owner
23. `opt.data.virtual-structural-ops`
24. `opt.data.virtual-capture`

### Wave G — deep representation projects
25. `opt.runtime.typed-scalar-locals`
26. `opt.data.typed-collection-layout`

## Mandatory re-profile gate

After rank 13, rerun canonical Ecom pricing/fiscal workloads with structural counters and reorder the residual queue. If loop-time Data allocation/projection largely disappears, deprioritize compact Data/prepared projection. If residual exact non-inlined calls dominate, promote the internal product ABI. If multiword Int products remain material, promote numeric-range plus native-slot layout. If >2-word ProductStorage heap buffers remain common, evaluate small-word arena storage. If nested Data/Tuple/Record objects dominate retained bytes, promote materialized nested flattening. If interpreter service dominates, promote reactor work.

## Existing baseline

The current runtime optimization status on this branch records matched post-Weave release timings near:

- `pricingEnterpriseBatch`: 166.28 ms;
- `pricingStressBatch`: 1677.84 ms;
- `signedFiscalRoundingBatch`: 90.15 ms.

These are baseline evidence, not attributed benefit for any new ticket.

## Reading order

1. this README;
2. [STATUS.md](STATUS.md);
3. [DECISIONS.md](DECISIONS.md);
4. [ticket register](tickets/README.md);
5. [architecture skeleton](architecture/README.md);
6. [verification skeleton](verification/README.md);
7. [open questions](QUESTIONS.md).

## Relationship to existing work

- `docs/plans/runtime-opt/` remains the record for current Ecom-driven runtime optimization.
- `docs/plans/runtime-intrinsics-fast-path/` remains authoritative for RIF architecture.
- LANG005 implementation records remain authoritative for existing product scalar replacement.
- This workspace owns the new cross-layer evaluation and namespaced planned-ticket decomposition.
