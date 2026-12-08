# Evaluate Data optimization status

Status: **PLANNING / 26 RANKED WORK ITEMS / 21 PLAN-OWNED TICKETS NOT YET AUTHORIZED**
Branch seed: `feat/const-data` @ `5a6818fb6814a84ac621a6ba1797d87e70eea74e`
Re-audited local HEAD: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
Updated: 2026-12-07

## Current phase

Decomposition and evidence planning. No `opt.*` ticket in this plan is authorized merely by being listed.

## Current facts

- LANG005 product scalar replacement/allocation sinking is production-enabled.
- The production planner still rejects `MutableBinding` and `ReassignedBinding`; this blocks the plan's own `let mut total = Money(0)` -> `total_minor` pricing target until `opt.data.mutable-local-scalarization` lands.
- Immutable alias propagation, general same-shape CFG product joins, and captured multi-leaf product ABI remain separate extensions rather than completed LANG005 behavior.
- Data construction/component bytecodes already exist.
- `opt.data.component-field-access-specialization` (slice A) already bounds ordinary materialized Data projection work to one classification/descriptor/mapping pass.
- Current ordinary semantic `Int` product fields lower to `ProductSlotRepr::Value`, not `Int64`; one `Int` component therefore normally consumes two physical words and two `Int` components four unless stronger representation authority applies.
- `ProductStorage` keeps at most two physical words inline; larger products use `ProductWords::Heap(Box<[u64]>)`.
- `Object::Tuple` is inline while `Object::Data` and `Object::Record` are boxed; `opt.product.arena-inline-payload` must test whether those payloads can be inlined while preserving the existing 48-byte `Object` invariant.
- Immediate-Int RIF lanes already cover implemented arithmetic slices, but semantic `Int` alone is not physical-width proof.

## First-wave target

The first integrated compiler wave ends at rank 13. It is not successful merely because exact calls inline: the pricing accumulator, aliases, lazy boundaries, and same-shape joins must be able to remain in virtual leaf form through the hot region.

## Hard re-profile gate

After rank 13, rerun canonical Ecom pricing/fiscal workloads with materialization/allocation/projection/call counters. Use that evidence to choose among native slot layout, small-word arena storage, unboxed exact-call ABI, nested materialized flattening, prepared component access, residual compact one-field representation, and deeper runtime representation work.