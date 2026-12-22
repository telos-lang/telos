# Evaluate Data optimization ticket register

Lifecycle follows the linked canonical ticket. Verification and result labels apply only to the scope recorded there.

This register coordinates **26 ranked work items**. Each row links to its canonical ticket and records that ticket's current lifecycle state.

## Dependency spine

```text
opt.data.materialization-attribution
          |
          +-----------------------------> opt.product.arena-inline-payload
          |                                  (independent size-gated quick win)
          v
opt.proof.optimization-facts
          |
          v
opt.call.statically-selected-direct-invoke
          |
          v
opt.call.exact-inline
          |
          +--> opt.call.virtual-callable-capability
          |
          +--> opt.data.mutable-local-scalarization
          +--> opt.data.alias-propagation
          +--> opt.data.lazy-materialization
          +--> opt.data.cfg-product-joins
          |
          v
opt.data.inlined-call-scalarization
          |
          v
     RE-PROFILE GATE
          |
          +--> opt.proof.numeric-range
          |       +--> opt.data.proven-native-slot-layout
          |
          +--> opt.product.small-word-arena-storage
          +--> opt.call.unboxed-product-abi
          +--> opt.data.materialized-nested-flattening
          +--> residual projection/static/compact/observation work
```

`opt.runtime.safepoint-polling-fast-path` remains largely independent. `opt.runtime.typed-scalar-locals`, `opt.data.virtual-capture`, and `opt.data.typed-collection-layout` are deliberately deeper follow-ons rather than prerequisites for the first product-elimination wave.

## Ranked tickets

| Rank | Ticket | Priority | Effort | State |
|---:|---|---|---|---|
| 1 | [`opt.bytecode.scratch-free-hot-lowering`](../../../../../tasks/closed/opt.bytecode.scratch-free-hot-lowering.md) | P0 | M | CLOSED / VERIFIED |
| 2 | [`opt.bytecode.store-pop-fusion`](../../../../../tasks/planned/opt.bytecode.store-pop-fusion.md) | P0 | S–M | PLANNED |
| 3 | [`opt.data.materialization-attribution`](../../../../../tasks/planned/opt.data.materialization-attribution.md) | P0 | S–M | PLANNED |
| 4 | [`opt.product.arena-inline-payload`](../../../../../tasks/planned/opt.product.arena-inline-payload.md) | P0–P1 | S–M | PLANNED |
| 5 | [`opt.proof.optimization-facts`](../../../../../tasks/planned/opt.proof.optimization-facts.md) | P0 | M–L | PLANNED |
| 6 | [`opt.call.statically-selected-direct-invoke`](../../../../../tasks/open/opt.call.statically-selected-direct-invoke.md) | P0 | M–L | OPEN |
| 7 | [`opt.call.exact-inline`](../../../../../tasks/planned/opt.call.exact-inline.md) | P0 | L | PLANNED |
| 8 | [`opt.call.virtual-callable-capability`](../../../../../tasks/planned/opt.call.virtual-callable-capability.md) | P0–P1 | L | PLANNED |
| 9 | [`opt.data.mutable-local-scalarization`](../../../../../tasks/planned/opt.data.mutable-local-scalarization.md) | P0–P1 | M–L | PLANNED |
| 10 | [`opt.data.alias-propagation`](../../../../../tasks/planned/opt.data.alias-propagation.md) | P1 | M–L | PLANNED |
| 11 | [`opt.data.lazy-materialization`](../../../../../tasks/planned/opt.data.lazy-materialization.md) | P1 | M–L | PLANNED |
| 12 | [`opt.data.cfg-product-joins`](../../../../../tasks/planned/opt.data.cfg-product-joins.md) | P1 | L | PLANNED |
| 13 | [`opt.data.inlined-call-scalarization`](../../../../../tasks/planned/opt.data.inlined-call-scalarization.md) | P0–P1 | L–XL | PLANNED |
| 14 | [`opt.proof.numeric-range`](../../../../../tasks/planned/opt.proof.numeric-range.md) | P1–P2 | L | PLANNED |
| 15 | [`opt.data.proven-native-slot-layout`](../../../../../tasks/planned/opt.data.proven-native-slot-layout.md) | P1–P2 | L | PLANNED |
| 16 | [`opt.product.small-word-arena-storage`](../../../../../tasks/planned/opt.product.small-word-arena-storage.md) | P1–P2 | M–L | PLANNED |
| 17 | [`opt.call.unboxed-product-abi`](../../../../../tasks/planned/opt.call.unboxed-product-abi.md) | P2 | XL | PLANNED |
| 18 | [`opt.data.materialized-nested-flattening`](../../../../../tasks/planned/opt.data.materialized-nested-flattening.md) | P2 | L–XL | PLANNED |
| 19 | [`opt.runtime.safepoint-polling-fast-path`](../../../../../tasks/open/opt.runtime.safepoint-polling-fast-path.md) | P1 | M–L | OPEN / PARTIAL |
| 20 | [`opt.data.component-field-access-specialization`](../../../../../tasks/open/opt.data.component-field-access-specialization.md) | P1 | M | OPEN / PARTIAL |
| 21 | [`opt.data.static-folding`](../../../../../tasks/planned/opt.data.static-folding.md) | P1 | M | PLANNED |
| 22 | [`opt.data.compact-immutable-values`](../../../../../tasks/open/opt.data.compact-immutable-values.md) | P2 | L | OPEN |
| 23 | [`opt.data.virtual-structural-ops`](../../../../../tasks/planned/opt.data.virtual-structural-ops.md) | P2 | M–L | PLANNED |
| 24 | [`opt.data.virtual-capture`](../../../../../tasks/planned/opt.data.virtual-capture.md) | P2 | L–XL | PLANNED |
| 25 | [`opt.runtime.typed-scalar-locals`](../../../../../tasks/planned/opt.runtime.typed-scalar-locals.md) | P2–P3 | XL | PLANNED |
| 26 | [`opt.data.typed-collection-layout`](../../../../../tasks/planned/opt.data.typed-collection-layout.md) | P3 | XL | PLANNED |

## Existing-work cross-reference

| Existing work | Relationship |
|---|---|
| RIF scratch-free lowering | `opt.bytecode.scratch-free-hot-lowering` |
| proposed `SetLocalPop` | `opt.bytecode.store-pop-fusion` |
| opt.data.compact-immutable-values attribution | `opt.data.materialization-attribution` |
| LANG005 mutable/reassigned bailout | `opt.data.mutable-local-scalarization` |
| LANG005 branch/phi bailout | `opt.data.cfg-product-joins` |
| `opt.call.statically-selected-direct-invoke` | Canonical selected-activation owner retained; exact-inline consumers reuse its activation seam. |
| opt.call.bound-exact-call-fast-path capability work | `opt.call.virtual-callable-capability` where compiler virtualization is legal |
| `opt.data.component-field-access-specialization` Slice B | Canonical prepared component-access owner retained; no additional ticket. |
| current `Object::Data(Box<_>)` / `Object::Record(Box<_>)` | `opt.product.arena-inline-payload` |
| current two-word `ProductWords::Inline` limit | `opt.product.small-word-arena-storage` |
| current `Int -> ProductSlotRepr::Value` lowering | `opt.proof.numeric-range` + `opt.data.proven-native-slot-layout` |
| virtual recursive product flattening | `opt.data.materialized-nested-flattening` for residual backing stores |
| `opt.runtime.safepoint-polling-fast-path` | Canonical reactor/safepoint owner retained; no additional ticket. |
| `opt.data.compact-immutable-values` | Canonical residual compact-representation owner retained; no additional ticket. |
| LANG005 extensions | alias propagation, lazy materialization, mutable locals, CFG joins, inlined-call scalarization |

Existing tickets are not automatically closed/superseded by this plan. Reconcile lifecycle records explicitly when implementation is authorized.
