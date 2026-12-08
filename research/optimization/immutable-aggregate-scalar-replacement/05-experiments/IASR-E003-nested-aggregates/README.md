# IASR-E003 — nested aggregate coordinate qualification

## Question

Does the current LANG005 recursive virtual-shape representation address nested leaves correctly when the nested product begins at a nonzero flattened offset?

## Source-derived hypothesis

No. build_virtual_shape currently records nested child leaf offsets using the parent's running root offset, while lowering and projection consumers add the parent offset again. A directly nested constructor in a later component should therefore discriminate the bug.

The first-component control case is included because parent offset zero masks the inconsistency.

## Fixture

fixtures/nonzero-nested-offset.telos

Expected semantic values under canonical product lowering:
- nestedSecond = 1020
- nestedFirst = 3040

The optimized run must produce exactly the same values and must not read/write outside the leaf range allocated for the virtual product.

## Treatment

Compare the identical source with ProductOptimizationMode::Enabled and Disabled. Capture:
- success/failure and result values;
- emitted product/slot bytecode if accessible;
- planned VirtualShapePlan offsets;
- leaf reservation count;
- any runtime local-slot error.

## Status

Source analysis has confirmed the coordinate-system inconsistency. Runtime differential execution has not yet been performed. Do not mark the experiment measured until enabled/disabled executions and provenance are recorded.
