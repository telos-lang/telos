# Aggregate lifecycle — initial Data route

Evidence: live source anchors in [source-map](source-map.md). Scope: canonical positive-arity Data and local virtual route; other product families and semantic recipe production remain pending.

## Canonical construction

DataConstructionLoweringSpec carries canonical constructor ID, optional exact-type metadata, RuntimeTypeRecipe, ProductLayoutSpec, argument-to-component and component-to-logical mappings. The argument order and logical order are distinct. AnonymousProductConstructionLoweringSpec carries kind, layout and type recipe.

ConstructData { constructor, arity } in vm/dispatch.rs retrieves executable semantic recipe and descriptor cache. Closed recipes use per-site cache; Template recipes bind against active runtime type environment instead of caching a single specialization. Nullary LoadDataSingleton produces Value::data_singleton(desc_id) without ordinary heap object construction.

Positive-arity dispatch has two distinct branches. For represented slots it drains arguments into Vec<Value>, maps to slots and calls start_represented_data_build, then continues dispatch; this path must be traced for conversion, effects and suspension before authorizing virtual replacement. The ordinary branch copies up to eight arguments into a fixed local array and truncates stack, or drains larger arities into a Vec. construct_data_value_with_mapping_slice validates length, duplicate and out-of-range coordinates, maps arguments to logical order using arrays for <=8, otherwise vectors. construct_data_value_from_slice checks descriptor/layout and component count, returns singleton for nullary, otherwise ProductStorage::from_values followed by DataObject::new and heap.alloc(Object::Data(Box::new(data_obj))). This is a real aggregate box even when payload storage is inline. Exact allocation bytes and safepoints are not yet measured.

GetDataComponent increments product counters, pops receiver, calls read_data_component_or_represented and either pushes the Value or starts a represented slot read. Projection elimination must distinguish those paths. Physical materialized products trace through layout.value_slot_offsets() in heap/trace.rs:631; payload and metadata words reconstruct each Value for trace_value. This establishes object scanning only, not root coverage for virtual leaves.

## Local virtual route

ProductPlanner builds VirtualShapePlan from resolved lowering sites, rejects unsupported shapes and classifies binding uses. Current policy is at most eight leaves and recursive shape discovery stops when depth >4. Candidate decisions are keyed by canonical BindingId and source range; ephemeral projections have a separate range-indexed map. Shape variants carry Data construction, anonymous tuple/record spec or exact VariantId.

reserve_virtual_binding_slots reserves a contiguous run of Value frame locals (head has source symbol, trailing leaves scratch symbols), emitting ReserveScratchLocal for each. compile_virtual_constructor_into_slots evaluates component expressions in source order; the inspected tuple branch emits SetLocal and Pop per scalar, recursively writes nested shapes. Scalar projection emits GetLocal; nested subshape projection synthesizes ActiveVirtualProduct and materializes it. Whole Data materialization emits constituent loads or recursively materializes nested products in argument recipe order, registers the same construction spec and emits ConstructData or LoadDataSingleton. There is no demonstrated persistent cache in the inspected implementation; materialization_spec alone does not establish a cached Value.

## Audit obligations

1. Follow canonical recipe production and verify whether defaults/represented components/hidden slots can enter this route.
2. Verify nested offset arithmetic: shape construction passes current leaf offset into recursion while scalar_offset_for_path and lowering add parent offsets. Nonzero-start nested cases deserve a focused differential fixture; this is a suspected mismatch, not a confirmed defect.
3. Follow the complete Data lowering arms and runtime conversion pipeline; prove evaluation order and errors preserved.
4. Establish whether argument mapping failures are exclusively impossible for validated canonical recipes or can be runtime-observable.
5. Verify actual tracing of locals/scratch slots, suspended frames, native roots and exceptions. No GC test executed.
6. Trace tuple, record, exact variant, Option and static constants separately; do not generalize Data semantics to these.

No production changes or benchmark claims.
