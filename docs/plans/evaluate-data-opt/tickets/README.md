# Evaluate Data optimization ticket register

All tickets are **PLANNED / NOT AUTHORIZED**.

## Dependency spine

```text
opt.data.materialization-attribution
          |
          v
opt.proof.optimization-facts
          |
          v
opt.call.selected-activation
          |
          v
opt.call.exact-inline
          |
          +--> opt.call.virtual-callable-capability
          |
          v
opt.data.inlined-call-scalarization
          |
          v
     RE-PROFILE GATE
          |
          +--> opt.data.prepared-projection
          +--> opt.data.compact-i32
          +--> opt.call.unboxed-product-abi
```

The two `opt.bytecode.*` tickets and `opt.runtime.reactor-safepoint-fast-path` are largely independent, subject to avoiding concurrent edits at shared lowering/interpreter seams.

## Ranked tickets

| Rank | Ticket | Priority | Effort | State |
|---:|---|---|---|---|
| 1 | [`opt.bytecode.scratch-free-intrinsic`](../../../workflow/tasks/planned/evaluate-data-opt/opt.bytecode.scratch-free-intrinsic.md) | P0 | M | PLANNED |
| 2 | [`opt.bytecode.store-pop-fusion`](../../../workflow/tasks/planned/evaluate-data-opt/opt.bytecode.store-pop-fusion.md) | P0 | S | PLANNED |
| 3 | [`opt.data.materialization-attribution`](../../../workflow/tasks/planned/evaluate-data-opt/opt.data.materialization-attribution.md) | P0 | S–M | PLANNED |
| 4 | [`opt.proof.optimization-facts`](../../../workflow/tasks/planned/evaluate-data-opt/opt.proof.optimization-facts.md) | P0 | M | PLANNED |
| 5 | [`opt.call.selected-activation`](../../../workflow/tasks/planned/evaluate-data-opt/opt.call.selected-activation.md) | P0 | M–L | PLANNED |
| 6 | [`opt.call.exact-inline`](../../../workflow/tasks/planned/evaluate-data-opt/opt.call.exact-inline.md) | P0 | L | PLANNED |
| 7 | [`opt.call.virtual-callable-capability`](../../../workflow/tasks/planned/evaluate-data-opt/opt.call.virtual-callable-capability.md) | P0–P1 | L | PLANNED |
| 8 | [`opt.data.alias-propagation`](../../../workflow/tasks/planned/evaluate-data-opt/opt.data.alias-propagation.md) | P1 | M | PLANNED |
| 9 | [`opt.data.lazy-materialization`](../../../workflow/tasks/planned/evaluate-data-opt/opt.data.lazy-materialization.md) | P1 | M | PLANNED |
| 10 | [`opt.data.inlined-call-scalarization`](../../../workflow/tasks/planned/evaluate-data-opt/opt.data.inlined-call-scalarization.md) | P0–P1 | L | PLANNED |
| 11 | [`opt.runtime.reactor-safepoint-fast-path`](../../../workflow/tasks/planned/evaluate-data-opt/opt.runtime.reactor-safepoint-fast-path.md) | P1 | M–L | PLANNED |
| 12 | [`opt.data.prepared-projection`](../../../workflow/tasks/planned/evaluate-data-opt/opt.data.prepared-projection.md) | P1 | M | PLANNED |
| 13 | [`opt.data.static-folding`](../../../workflow/tasks/planned/evaluate-data-opt/opt.data.static-folding.md) | P1 | M | PLANNED |
| 14 | [`opt.data.compact-i32`](../../../workflow/tasks/planned/evaluate-data-opt/opt.data.compact-i32.md) | P2 | L | PLANNED |
| 15 | [`opt.call.unboxed-product-abi`](../../../workflow/tasks/planned/evaluate-data-opt/opt.call.unboxed-product-abi.md) | P2 | XL | PLANNED |
| 16 | [`opt.proof.numeric-range`](../../../workflow/tasks/planned/evaluate-data-opt/opt.proof.numeric-range.md) | P2 | L | PLANNED |
| 17 | [`opt.data.typed-collection-layout`](../../../workflow/tasks/planned/evaluate-data-opt/opt.data.typed-collection-layout.md) | P3 | XL | PLANNED |

## Existing-work cross-reference

| Existing work | New relationship |
|---|---|
| RIF scratch-free lowering | `opt.bytecode.scratch-free-intrinsic` |
| proposed `SetLocalPop` | `opt.bytecode.store-pop-fusion` |
| RTO-009 attribution | `opt.data.materialization-attribution` |
| RTO-004 selected direct invoke | `opt.call.selected-activation` plus exact-inline consumers |
| RTO-005 capability work | `opt.call.virtual-callable-capability` where compiler virtualization is legal |
| RTO-006B prepared access | `opt.data.prepared-projection` |
| RTO-008 reactor/safepoint | `opt.runtime.reactor-safepoint-fast-path` |
| RTO-009 compact representation | `opt.data.compact-i32` |
| LANG005 extensions | alias propagation, lazy materialization, inlined-call scalarization |

Existing tickets are not automatically closed/superseded by this skeleton. Reconcile lifecycle records explicitly when implementation is authorized.
