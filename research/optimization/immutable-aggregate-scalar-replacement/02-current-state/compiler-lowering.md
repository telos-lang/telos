# Compiler lowering — M2 audit checkpoint

Evidence date: 2026-12-08. Live checkout: feat/const-data at HEAD 89fa9338f45d5be29527602568db8453853e3abb with unrelated dirty work preserved. Claims below are source-confirmed unless marked otherwise.

## Placement and data flow

LANG005 product virtualization is integrated directly into structured compiler lowering rather than a separate SSA pass.

1. Module lowering publishes canonical semantic recipes in ModuleLoweringSemantics.
2. ProductPlanner is created from that lowering and ProductOptimizationMode before body emission.
3. The planner walks the AST, discovers constructor-shaped initializers, classifies uses and produces ProductFunctionPlan.
4. Let lowering reserves persistent Value locals for a virtualized binding and calls compile_virtual_constructor_into_slots.
5. Expression lowering consults ephemeral_projections for constructor-to-projection cases and active_virtual_products for local reads/projections.
6. Whole transparent-product reads call emit_virtual_materialization.
7. Canonical bytecode such as ConstructData re-enters the normal VM descriptor/layout/materialization path.

The planner consumes canonical BindingId, DataConstructorId, VariantId and lowering recipes. It does not invent semantic type identity.

## Existing representation model

VirtualShapePlan recursively maps logical components to leaf offsets. ProductFunctionPlan stores binding decisions by BindingId/range plus ephemeral constructor projections. ActiveVirtualProduct attaches one shape to a contiguous Value-local range beginning at head_slot.

The physical lowering is therefore stronger than ordinary boxed Data but weaker than native scalar execution: every current leaf is still a universal Value local, with ReserveScratchLocal, SetLocal/Pop and GetLocal traffic where applicable.

## Planning limits

Current source establishes:
- maximum eight flattened leaves;
- nested shape discovery returns None after depth > 4;
- mutable, captured and reassigned bindings are rejected;
- transparent products reject multiple whole-value uses and deeper-loop repeated whole uses;
- enum virtualization requires zero whole-value uses and an exact match use;
- dynamic pack/expand construction is rejected.

These mix correctness and profitability policy. The M2 audit must classify each before changing eligibility.

## Confirmed nested-offset defect

build_virtual_shape is entered for roots with current_leaf_offset = 0. For each component it keeps a running leaf_offset. When a nested constructor is found, recursion is called as:

    build_virtual_shape(child, leaf_offset, depth + 1)

The child therefore records leaf offsets in the root coordinate system. At the same time the parent records NestedProduct.leaf_offset = leaf_offset.

All inspected consumers treat the child offsets as subshape-relative:
- compile_virtual_constructor_into_slots computes nested_head = head_slot + parent_leaf_offset and then scalar lowering computes target_slot = nested_head + child_leaf_offset;
- scalar_offset_for_path recurses into the child and adds parent leaf_offset to the returned child offset;
- subshape_offset_for_path does the same;
- recursive materialization constructs a child ActiveVirtualProduct at parent head + parent leaf_offset, then reads child offsets relative to that head.

For a root shape [scalar A, nested B(x,y)], the planner records parent B offset 1 and child offsets x=1,y=2. Lowering consequently addresses x at 1+1=2 and y at 1+2=3 instead of 1 and 2. The second address can exceed the three-slot reservation.

This is a source-confirmed coordinate-system inconsistency. The repair is not authorized in this research task. The correct design must choose one invariant—preferably subshape-relative offsets with parent composition at traversal—and test it recursively.

## Coverage gap

Existing test_nested_data_scalar_replacement_in_function constructs Point values into p1/p2 variables and then constructs Pair(p1,p2), so Pair does not recursively discover nested constructor expressions. test_nested_mixed_product_scalar_replacement similarly nests identifiers and only checks a constant result. Neither discriminates a nonzero-start nested direct constructor.

Required differential fixture:

    data Point(_ x: Int, _ y: Int)
    data Tagged(_ tag: Int, _ point: Point)

    let v = Tagged(7, Point(10, 20))
    consume(v.point.x, v.point.y)

Run enabled and disabled product optimization and inspect both result and emitted/local-slot accesses. Add deeper nesting and an ephemeral direct projection variant.

## Next lowering audit

Trace exact scope/liveness release, parallel assignment needs, branch/loop lowering, exact-inline placement, and whether leaf slots can reuse existing operands instead of always reserving new contiguous locals. Do not introduce SSA until those constraints show the current structured lowering is insufficient.

## Structured control-flow feasibility

The existing compiler already maintains stable frame height across structured loops and nested branches. Nested scopes can end with end_scope_releasing_locals, which emits ReleaseScratchLocal in reverse slot order; loop break/continue paths release locals back to LoopContext.base_num_locals before jumping. while-let reserves one value slot before the loop and overwrites it only after evaluating the next RHS.

Ordinary mutable-local assignment also evaluates the complete RHS before emitting SetLocal. This is the right publication order for a one-Value binding. A scalarized product assignment cannot naively repeat this field-by-field when RHS leaves alias destination leaves: all RHS leaves or a proven safe move schedule must be established before overwriting destinations. T0145's simultaneous-update requirement is therefore an extension of an existing compute-then-publish invariant.

Ordinary if expressions compile each arm onto the same operand-stack continuation and enforce compatible frame height through scope cleanup; they do not currently create a product-aware merge plan. This suggests T0147 can first be tested as a structured lowering extension: allocate/stabilize demanded leaf destinations before the branch, let each predecessor populate them, release predecessor-private temporaries, then continue at the common label. Full SSA is not yet justified.

The discriminating cases remain parallel-copy cycles, mixed virtual/materialized predecessors, branch-local failure before publication, zero-trip loops, break/continue exits and captured destinations. E004/E006 should establish whether the structured model is sufficient before introducing a new CFG IR.
