# Profitability model — provisional

Status: HYPOTHESIS / PRE-M3. Correctness eligibility is evaluated before this model.

## Objective

Prefer virtualization when repeated canonical construction/materialization cost exceeds the persistent frame, copy, and code-size cost introduced by virtual leaves.

The model must be kind- and layout-aware.

## Source-level score

A useful conceptual score is:

    benefit =
        dynamic_constructions_avoided * canonical_construction_cost
      + dynamic_projections_simplified * projection_cost
      + dynamic_rematerializations_avoided * materialization_cost

    cost =
        live_frame_slot_cost
      + dynamic_leaf_commit_cost
      + staging_cost
      + code_size_cost
      + remaining_materialization_cost

Accept only when benefit clearly exceeds cost, subject to hard budgets.

M3 does not need to implement this exact arithmetic. It needs to collect the terms.

## Strong candidates

High expected benefit:
- loop-carried small Data rebuilt every iteration;
- exact inlined method returning a small product immediately projected/rebound;
- nested products whose canonical form has Box<DataObject>/Box<RecordObject> plus ProductWords::Heap;
- hot product joins followed by projections;
- products with no whole-value boundary in the hot region.

## Weak candidates

Potentially weak:
- cold single-use product;
- one/two-word Tuple with one projection and long live range;
- product whose continuation immediately requires a canonical whole value;
- large Value-leaf product kept alive across substantial code;
- branch join where every path already has a canonical materialized value and post-join use is whole-value.

## Kind-sensitive prior

Before measurement, use qualitative priors only:

Data / Record:
- higher allocation-elimination prior because positive-arity object payload is boxed;
- Data representation effects may veto legality.

Tuple:
- lower allocation-elimination prior for compact <=2-word shapes because TupleObject is inline in the arena object and ProductStorage is inline;
- still attractive in hot repeated construction because guest arena allocation and descriptor/storage work remain.

## Layout-sensitive prior

For the same logical leaf count:
- Value-heavy layout -> canonical payload size is closer to virtual-frame payload size;
- Float/Bool/Symbol-heavy layout -> canonical ProductStorage can be denser than virtual Value locals;
- typed native virtual lanes from T0148 would change this tradeoff substantially.

Do not use logical leaf count as physical-byte equivalence.

## Dynamic multiplier

Loop depth is only a static proxy. M3 should prefer measured site execution counts.

Example:

    8-leaf product created once, live across 100k iterations

may be worse to flatten than:

    2-leaf product reconstructed 100k times

even though the first is larger. Dynamic construction count is the dominant missing term.

## Materialization frontier

One whole-value use does not automatically defeat virtualization.

If construction/projection is hot and one whole materialization is cold, allocation sinking can still be highly profitable. Conversely, an immediate whole-value consumer makes current NoProfitableVirtualUse reasonable.

## Mutable products

For T0145, compare per-assignment canonical construction/allocation against RHS leaf staging plus L direct commits and one persistent L-slot frame region.

Loop-carried reassignment is the strongest case because frame cost is paid once while allocation cost multiplies with iterations.

## Joins

For T0147, destination leaf storage is paid once per live join while transfer cost is paid per executed predecessor. Decomposing an already-materialized incoming value adds projection cost.

Prefer a materialized bridge only when the post-join virtual region avoids enough later work.

## Anonymous product reachability

Current Tuple/Record shape/rematerialization support should not be scored as if direct projections were already optimized.

Until exact Tuple/Record structural operations are recognized, many anonymous-product candidates will have zero virtual-safe projections and be rejected. M3 attribution must distinguish shape discovered, no recognized virtual-safe use, and actually virtualized.

## Hard ceilings

Until measured:
- preserve MAX_VIRTUAL_PRODUCT_LEAVES = 8;
- preserve bounded flatten depth;
- cap staging at a small multiple of leaf budget;
- decline joins with excessive predecessor*leaf transfer count;
- decline source closure capture outside explicitly qualified boundaries.

Hard ceilings prevent compiler/frame pathologies; profitability decides within them.