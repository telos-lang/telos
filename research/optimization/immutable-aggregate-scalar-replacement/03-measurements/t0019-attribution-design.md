# T0019 attribution design — research refinement

Status: research specification only. T0019 `opt.data.materialization-attribution` remains the implementation owner. No production instrumentation is authorized by this document.

## 1. Objective

Produce a lossless enough ledger to answer four separate questions:

1. Which source product constructions were recognized?
2. Why did each recognized construction remain canonical or become virtual?
3. Where did an already-virtual value cross back into canonical whole-value representation?
4. Which of those emitted sites executed dynamically and actually allocated?

The current aggregate CompilerProductVirtualized/CompilerProductMaterialized counters cannot answer these questions.

## 2. Do not overload one reason enum

Use separate diagnostic domains.

### Shape discovery

Conceptual result:

```rust
enum ShapeBuildOutcome {
    Virtual(VirtualShapePlan),
    NotAProduct,
    Rejected(ShapeBuildReason),
}
```

Initial ShapeBuildReason vocabulary:

- NullaryImmediate
- MissingLoweringEvidence
- DynamicExpansion
- UnsupportedConstructionForm
- LeafBudgetExceeded
- RecursionBudgetReachedPartial
- VariantWitnessEnvironment
- OpenOrSymbolicShape
- InternalMappingMismatch

A recursion budget can produce a valid parent with one child treated as a scalar Value. Record that as partial flattening rather than necessarily rejecting the parent.

### Planner decision

Keep legality/profitability decisions separate:

- OptimizationDisabled
- ModuleOrGlobalBoundary
- MutableBinding
- CapturedBinding
- ReassignedBinding
- MultipleWholeValueUses
- RepeatedLoopWholeUse
- NoProfitableVirtualUse
- EnumWholeValueObserved
- other current/future planner policy

### Materialization frontier

A virtual value that later materializes needs a consumer cause, not a planner rejection:

- WholeLocalRead
- NestedSubshapeProjection
- ReturnValue
- CallReceiver
- CallArgument
- CallableCapture
- StoreBoundary
- StructuralObservation
- JoinBridge
- CanonicalFallback

The current compiler can initially emit only the causes it can prove. Never infer a more specific cause from selector spelling or bytecode shape.

## 3. Diagnostic use context

Current ProductPlanner UseContext loses most whole-value intent. For attribution builds, introduce an observation-only context equivalent to:

```rust
enum ProductUseKind {
    ScalarProjection { path: Box<[u32]> },
    WholeValue(WholeValueCause),
    AssignmentTarget,
    MatchScrutinee,
}
```

WholeValueCause should be threaded by the AST visitor from return, call receiver/argument, callable-reference receiver, collection/index/store operands and generic value contexts.

This does not require the optimizer legality logic to depend on every diagnostic distinction.

## 4. Static records

### Candidate record

```text
ProductPlanRecord
  owner/callable
  source_range
  binding_id?
  product_kind
  exact semantic identity
  leaf_count
  flattening_depth/partial flag
  shape_build_outcome
  use_summary
  planner_decision
```

Record ephemeral direct constructor projections too; otherwise the denominator omits one of LANG005's successful virtualization paths.

### Frontier record

```text
ProductMaterializationSite
  owner/callable
  origin_binding/value id when available
  origin_range
  consumer_range
  cause
  product_kind
  leaf_count
  emitted_ip
  emitted_opcode
  construction_semantics_index
```

Only the outer call to emit_virtual_materialization is a source frontier event. Recursive child reconstruction belongs to the same event unless a separately requested nested subshape caused the frontier.

## 5. Runtime counters

Activate existing declared counters at their actual owners:

- ProductCounters.construct_data at Bytecode::ConstructData dispatch;
- ProductCounters.load_singleton at LoadDataSingleton if needed;
- HeapCounters.data_allocations remains the guest Data arena-insertion authority.

Add targeted counters for secondary Data storage:

- data_object_box_allocations;
- product_words_heap_allocations;
- product_words_heap_requested_bytes;
- optional product_storage_inline_constructions.

Represented Data needs separate adapter counters:

- initialize attempts/completions;
- read attempts/completions;
- failures/transfers where practical.

A ConstructData execution can start represented initialization and raise before DataObject allocation, so do not assert equality between construct_data and data_allocations.

## 6. Per-site runtime attribution

High-cardinality per-site maps should not be added to the normal timing binary.

Use a dedicated diagnostic feature/sink, conceptually:

```text
RuntimeProductSiteKey
  executable identity
  instruction pointer
  construction semantics index

RuntimeProductSiteCounters
  executions
  represented_initialize_attempts
  represented_initialize_completions
  data_allocations
  secondary_host_allocations
```

For the first research implementation, executable identity only needs to be stable within one captured compiler/runtime report. Do not expand the stable artifact schema merely to create a global site UUID.

## 7. Correlation

The compiler already knows `chunk.code.len()` immediately before emission and source spans are attached to instructions. Correlate static frontier records to runtime by callable/chunk identity plus emitted IP. Source range is supporting provenance, not necessarily a unique key.

If an artifact-backed run later needs cross-process correlation, add a compact diagnostic side table under an explicit artifact/version decision. Do not put it into portable production artifacts by default.

## 8. Zero-cost-off requirement

- aggregate perf counters remain suitable for low-cardinality totals;
- high-cardinality plan/site records require a diagnostic feature or explicit sink;
- no BTreeMap/HashMap insertion on production hot paths when attribution is disabled;
- runtime-counters builds are not wall-clock benchmark binaries.

## 9. Canonical M3 report

For each workload:

```text
static
  product constructions seen
  shape-build outcomes
  planner virtualized/rejected
  ephemeral projections
  rematerialization sites by cause

dynamic
  ConstructData executions
  Data arena allocations
  DataObject boxes
  ProductWords heap boxes/bytes
  represented initialize/read attempts+completions
  top emitted materialization sites
  projection/scratch/frame/send/GC counters
```

Then rank T0024/T0025/T0145/T0147/T0026/T0031 from dynamic causes, not source-site counts.

## 10. Acceptance checks

Instrumentation is trustworthy only if focused fixtures prove:

- nullary immediate is not reported as NoResolvedConstruction;
- >8-leaf root reports LeafBudgetExceeded;
- expansion reports DynamicExpansion;
- ephemeral constructor projection appears in the denominator;
- a whole local read produces one frontier record even when nested reconstruction recurses;
- call receiver versus call argument remain distinguishable;
- represented initialization that throws increments attempt but not completion/allocation;
- optimized/disabled semantic results remain identical;
- disabled instrumentation has no high-cardinality allocation path.

## Anonymous-product attribution additions

Tuple/Record need explicit counters; heap.other_allocations is not sufficient.

Runtime diagnostic fields should include at least:

- product.build_static_tuple executions;
- product.build_static_record executions;
- product.tuple_arena_allocations;
- product.record_arena_allocations;
- product.record_object_box_allocations;
- product.product_words_heap_allocations by product kind;
- product.product_words_requested_words/bytes by kind;
- product.anonymous_shape_register_requests and new entries;
- product.anonymous_layout_register_requests and new entries;
- product.anonymous_descriptor_register_requests and new entries;
- product.anonymous_closed_type_environment_clones where observable without invasive allocation hooks.

Compiler records should include canonical static ProductLayoutSpec word count/repr summary where known. This allows M3 to compare Value-leaf frame pressure against the materialized physical layout.

Also record shape-discovered-but-no-recognized-virtual-use separately. E012 shows that this is currently the important Tuple/Record state; collapsing it into NoProfitableVirtualUse hides a capability gap.

Do not infer host allocator calls solely from guest heap insertion counters. BuildStaticTuple/Record use temporary Rust vectors and may allocate secondary ProductStorage/RecordObject boxes independently.