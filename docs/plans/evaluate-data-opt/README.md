# Evaluate Data optimization

Status: **PLANNING SKELETON / tickets not yet authorized for implementation**  
Branch snapshot used to seed the workspace: `feat/const-data` @ `5a6818fb6814a84ac621a6ba1797d87e70eea74e`  
Created: 2026-12-06

## Mission

This workspace evaluates the next optimization wave for Telos transparent immutable product values, with Data as the primary workload and call/bytecode/runtime/proof work split into independent namespaces when the optimization is not intrinsically a Data concern.

> For transparent immutable products, avoid creating a runtime object until a language-semantic boundary actually requires a universal materialized `Value`. Carry compiler-proven structure through locals, aliases, exact calls, inlined bodies, projections, and results; materialize only on the dynamic, opaque, reflective, or escaping boundary.

This plan **does not reopen LANG005 scalar replacement**. The production product optimizer already virtualizes Data/Tuple/Record/Variant values. The first Data ticket attributes why hot values still materialize, then the plan attacks those boundaries.

## Namespace ownership

| Namespace | Owns |
|---|---|
| `opt.data.*` | transparent product virtualization, materialization, projection, static/compact representation, future collection layout |
| `opt.call.*` | selected activation, exact inlining, callable-capability virtualization, future unboxed product call ABI |
| `opt.bytecode.*` | executable bytecode traffic/fusion independent of Data semantics |
| `opt.runtime.*` | interpreter/runtime service overhead independent of a particular value type |
| `opt.proof.*` | optimization-facing projection of authoritative semantic/physical facts |

## Ranked queue

| Rank | Ticket | Priority | Effort | Benefit | Gate |
|---:|---|---|---|---|---|
| 1 | [`opt.bytecode.scratch-free-intrinsic`](../../workflow/tasks/planned/evaluate-data-opt/opt.bytecode.scratch-free-intrinsic.md) | P0 | M | Very high | immediate |
| 2 | [`opt.bytecode.store-pop-fusion`](../../workflow/tasks/planned/evaluate-data-opt/opt.bytecode.store-pop-fusion.md) | P0 | S | High | immediate |
| 3 | [`opt.data.materialization-attribution`](../../workflow/tasks/planned/evaluate-data-opt/opt.data.materialization-attribution.md) | P0 | S–M | Enabler / very high leverage | attribution |
| 4 | [`opt.proof.optimization-facts`](../../workflow/tasks/planned/evaluate-data-opt/opt.proof.optimization-facts.md) | P0 | M | Strategic enabler | wave dependency |
| 5 | [`opt.call.selected-activation`](../../workflow/tasks/planned/evaluate-data-opt/opt.call.selected-activation.md) | P0 | M–L | High | wave dependency |
| 6 | [`opt.call.exact-inline`](../../workflow/tasks/planned/evaluate-data-opt/opt.call.exact-inline.md) | P0 | L | Very high | wave dependency |
| 7 | [`opt.call.virtual-callable-capability`](../../workflow/tasks/planned/evaluate-data-opt/opt.call.virtual-callable-capability.md) | P0–P1 | L | Very high in pricing | wave dependency |
| 8 | [`opt.data.alias-propagation`](../../workflow/tasks/planned/evaluate-data-opt/opt.data.alias-propagation.md) | P1 | M | High | wave dependency |
| 9 | [`opt.data.lazy-materialization`](../../workflow/tasks/planned/evaluate-data-opt/opt.data.lazy-materialization.md) | P1 | M | High | wave dependency |
| 10 | [`opt.data.inlined-call-scalarization`](../../workflow/tasks/planned/evaluate-data-opt/opt.data.inlined-call-scalarization.md) | P0–P1 | L | Very high | wave dependency |
| 11 | [`opt.runtime.reactor-safepoint-fast-path`](../../workflow/tasks/planned/evaluate-data-opt/opt.runtime.reactor-safepoint-fast-path.md) | P1 | M–L | High global | independent P1 |
| 12 | [`opt.data.prepared-projection`](../../workflow/tasks/planned/evaluate-data-opt/opt.data.prepared-projection.md) | P1 | M | Medium–high residual | post-rank-10 re-profile |
| 13 | [`opt.data.static-folding`](../../workflow/tasks/planned/evaluate-data-opt/opt.data.static-folding.md) | P1 | M | Medium | post-rank-10 re-profile |
| 14 | [`opt.data.compact-i32`](../../workflow/tasks/planned/evaluate-data-opt/opt.data.compact-i32.md) | P2 | L | Medium residual | post-rank-10 re-profile |
| 15 | [`opt.call.unboxed-product-abi`](../../workflow/tasks/planned/evaluate-data-opt/opt.call.unboxed-product-abi.md) | P2 | XL | Potentially very high | post-rank-10 re-profile |
| 16 | [`opt.proof.numeric-range`](../../workflow/tasks/planned/evaluate-data-opt/opt.proof.numeric-range.md) | P2 | L | Medium–high in numeric kernels | post-rank-10 re-profile |
| 17 | [`opt.data.typed-collection-layout`](../../workflow/tasks/planned/evaluate-data-opt/opt.data.typed-collection-layout.md) | P3 | XL | Very high in data-heavy collections | post-rank-10 re-profile |

## Implementation waves

### Wave A — remove known interpreter waste
1. `opt.bytecode.scratch-free-intrinsic`
2. `opt.bytecode.store-pop-fusion`
3. `opt.data.materialization-attribution`

### Wave B — establish proof and selected-call substrate
4. `opt.proof.optimization-facts`
5. `opt.call.selected-activation`

### Wave C — expose hot bodies and callable captures
6. `opt.call.exact-inline`
7. `opt.call.virtual-callable-capability`

### Wave D — carry product virtualization through the exposed region
8. `opt.data.alias-propagation`
9. `opt.data.lazy-materialization`
10. `opt.data.inlined-call-scalarization`

**Stop after rank 10 and re-profile.** The remaining queue is not automatically authorized.

### Wave E — residual runtime/data work
11. `opt.runtime.reactor-safepoint-fast-path`
12. `opt.data.prepared-projection`
13. `opt.data.static-folding`
14. `opt.data.compact-i32`

### Wave F — deeper specialization
15. `opt.call.unboxed-product-abi`
16. `opt.proof.numeric-range`
17. `opt.data.typed-collection-layout`

## Mandatory re-profile gate

After rank 10, rerun canonical Ecom pricing/fiscal workloads with structural counters and reorder the residual queue. If loop-time Data allocation/projection largely disappears, deprioritize compact Data/prepared projection. If exact non-inlined calls dominate, promote the internal product ABI. If interpreter service dominates, promote reactor work. If arithmetic guards dominate, revisit numeric-range proofs.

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
