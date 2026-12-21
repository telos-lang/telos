# Allocation and storage transfer optimization

**Status:** Draft normative optimization architecture.
**Depends on:** 04-unit-nullary-tuple-identity.md, 12-runtime-intrinsic-tuple-members.md, 14-runtime-tuple-physical-representations.md, 15-o1-tuple-views-and-slicing.md, 16-tuple-realization-materialization-and-escape.md, 17-invocation-windows-and-tuple-rest-capture.md, 18-private-argument-assembly-and-forwarding.md, 22-lazy-metadata-backed-reflection-tuples.md, 29-portable-tuple-runtime-recipes-and-constants.md, 30-tuple-executable-instructions-and-validation.md, 35-private-lane-and-argument-machinery-consolidation.md, 36-virtual-product-provenance-and-scalar-replacement.md, 37-tuple-operation-fusion-and-elision.md, 38-rematerialization-and-product-optimizer-integration.md.
**Owns:** Physical allocation accounting, builder-to-carrier transfer, storage packing, bounded scratch reuse and allocation-aware carrier selection. 14/15/17/18/22 own the representation, lifetime and operation semantics.

## Purpose

Avoid unnecessary guest carrier allocations, host scratch buffers, repeated shape/layout work, copying and reification. These are separate costs. An O(1) immutable view can allocate a carrier; a zero-carrier scalar optimization can increase frame slots; a moved Vec<Value> can still require encoding into ProductStorage. Report each cost independently.

The desired end state is pay-for-what-is-observed: fixed calls transport arguments without first-class Tuple allocation; scalar observations may avoid carrier creation; escaping views share stable backing; dynamic construction pays for actual assembly/validation and required storage. No optimization bypasses source ordering, duplicate validation, typed result, rooting or resource/capacity checks.

## Inspected production baseline

| Source | Existing mechanism |
| --- | --- |
| telos-core/src/heap/pack_builder.rs | ArgumentPackBuilderObject: positional values, labels, labeled values, pending reservation, optional HashSet |
| telos-core/src/vm/dispatch.rs | FinishTuplePack drains take_parts, zips labels/values into Vec, then calls finish_tuple; InvokePack drains to private invocation transport |
| telos-core/src/product/mod.rs | finish_tuple uses duplicate check, separate label collection, appends labeled values, registers shape/layout/descriptor, encodes ProductStorage; finish_tuple_from_spec has exact recipe |
| telos-core/src/product/storage.rs | ProductWords Inline up to two u64 words, Heap Box<[u64]> otherwise; from_values encodes each logical component |
| telos-core/src/product/layout.rs | ProductSlotRepr Int64, Float64, Bool, Symbol, Value; layout offsets and trace offsets |
| telos-core/src/product/view.rs | TupleView get/count, allocating Vec helpers; legacy Pack view range access |
| telos-core/src/product/registry.rs | Layout registry interning |
| telos-core/src/heap/trace.rs | Existing GC object/product tracing |
| telos-core/src/vm/runtime_counters.rs | ProductCounters including storage loads, descriptor lookup, Data allocation |
| telos-observability/src/metric.rs | CompilerProductVirtualized and CompilerProductMaterialized counters |

The inspected builder allocates a HashSet when its label count reaches 8 (an internal tuning threshold). take_parts moves out three Vec buffers and clears the label index. Current finalization immediately constructs a zipped labeled-entry buffer, then separates labels again and re-encodes values. Static BuildStaticTuple pops operands into a Vec and reverses it before finalization. These are concrete optimization opportunities; neither a code-path inspection nor Vec ownership proves a measured allocation reduction.

Dynamic finish_tuple currently uses uniform Value component slots and no exact recipe at descriptor registration; the static spec path carries a layout and instantiates exact runtime type. Any storage transfer must preserve the required exact type of the constructed value, using the canonical runtime type observation/materialization authority. Do not claim a type guarantee solely from a buffer representation.

## Cost taxonomy

| Resource | Measure independently |
| --- | --- |
| Guest root/view/carrier | Dynamic allocation counts by kind and visible size |
| ProductWords heap storage | Word-buffer allocations, bytes initialized and encoded |
| Builder | Builder objects, lane buffers, label index and growth |
| Temporary transport | Zipped entry vectors, pop/reverse staging, outgoing argument copies |
| Shape/layout/descriptor | Interning lookups, cache hits/misses, allocations and type instantiation |
| Metadata | Carrier creation, backing retention, element reification and memoization |
| Frame/scratch | Slots reserved, high-water bytes, lifetime and rooting cost |
| Retained backing | Root size vs visible size, GC retention and detach cost |

Do not equate Rust heap allocations with guest arena allocations. Small inline word storage can eliminate a separate heap buffer while the guest root allocation remains. A shared view can avoid copying without eliminating its own carrier. A count/projection can eliminate both carrier and buffer but still evaluate constituent expressions. Distinguish cold shape interning from steady-state reuse.

## Builder ownership transfer

Logical transfer model:

~~~rust
struct CompletedArguments {
    positionals: OwnedRootedValues,
    labels: OwnedCanonicalSymbols,
    labeled_values: OwnedRootedValues,
    admission: ValidatedAssemblyState,
}
~~~

Illustrative fields. The transfer token denotes a completed private builder whose pending reservation is absent, counts agree, all labels are validated and unique, capacity is checked, contents are rooted, and single consumption is established. An untrusted bool or a caller's assertion is not proof. Enforce the protocol in 18/30; only verified internal constructors may create the completed representation. A builder drain consumes private assembly, not source Tuple backing.

The live take_parts(&mut self) clears the label index and moves three vectors but does not itself validate pending state or mark consumption; dispatch checks has_pending before drain. The target API consumes a verified builder token, transitions it irreversibly to Consumed (including error/unwind), and returns rooted completed lanes. A second drain, mutation or publication is invalid; zip must never silently truncate mismatched lanes. Transfer into a Tuple finalizer requires construction/layout/type authority; transfer into a call separately requires selector/call admission, checked residual mapping, setter handling and invocation capacity (17/30). Completed assembly is not call admission. No current GC defect is claimed without a reachable collection/reentry reproduction.

Offer a finalizer accepting lane-separated owned buffers directly. It can avoid the intermediate zipped Vec and repeated label split. If uniqueness and exact Symbol validation are established by the trusted completed state, avoid redundant duplicate scanning on that path only; generic public construction and imported/untrusted inputs retain validation. Any capacity failure remains explicit. Ensure all three buffers agree and use checked lengths/additions, not unchecked u32 casts. Do not publish partially encoded storage on error.

Invocation can drain directly into the existing admitted argument transport, preserving selector arity and setter value separation; it does not need a proper Tuple. Where outgoing argument ABI permits consuming the same staging buffers, avoid an intermediate guest carrier. For forwarding from an immutable realized or virtual source, borrow or stream under the lifetime contract; never take ownership of its contents.

## Physical encoding and transfer conditions

ProductStorage stores word-packed layout data, not Vec<Value>. The current from_values allocates/initializes word storage and converts each Value into the chosen slot representation. A moved input vector is not necessarily a moved ProductWords buffer. Do not transmute Vec<Value> to Vec<u64> or alias layout-incompatible bytes; capacity, alignment, element validity, ownership and GC tracing all matter.

Possible implementation strategies, in order of increasing proof burden:

1. Remove redundant intermediate Vecs and label recombination using checked lane-separated input.
2. Encode directly from rooted stack slices or lane iterators into one final ProductStorage buffer; avoid pop/reverse scratch where the VM stack discipline and ordering permit.
3. Reserve an exact known layout and fill its words once, retaining staged roots until commit. Preserve any required runtime type/represented-component semantics.
4. Transfer a uniquely owned already compatible backing only if layout, visible shape, exact type, allocation ownership and tracing are proven identical and no other consumer retains it.

No step mandates a new unsafe representation or changing the current Value ABI. Prefer safe owned buffers and existing layout/storage APIs; only use specialized zero-copy backing if separately proven and measured. A dynamic all-Value layout may still incur a single necessary encoding pass. Specializing Int64 requires actual representability (arbitrary-precision Int is not necessarily an immediate i64). A checked proper Int type alone does not authorize Int64 storage for all values. Preserve component representation and fallback layout selection.

## Construction and carrier selection matrix

| Source | Qualified preferred path | Fallback |
| --- | --- | --- |
| Empty | Unit | Same canonical Unit |
| Small fixed nonescaping | Scalar/local plan | Existing static Tuple construction |
| Fixed escaping | Direct exact-layout construction | Checked ordinary dense constructor |
| Existing stable slice/lane | Whole/root reuse or O(1) view | Dense copy if ABI requires it |
| Frame-local rest count/forward | Window/mapping, no carrier | Dense capture |
| Escaping rest backed by stable root | View/promotion when valid | Dense visible copy |
| Metadata count/selected read | Direct provider operation | Stable lazy carrier or dense baseline |
| Dynamic literal/expansion | Private builder, direct transfer | Checked ordinary finalizer |
| Dynamic invocation | Drain admitted private assembly | Existing checked transport |

Unit does not require a heap root or empty backing buffer. Whole-range view may reuse the existing realized Value. Canonical dense construction should not allocate one product per component solely to pack it; nested logical product boundaries still must be represented correctly where observed.

Root/view and metadata backing retention follows 14/15/22. Detach a small long-lived view from a large root only as an explicitly measured optional optimization with identical visible semantic identity. Do not introduce a copy merely because a view escapes. O(1) view construction means no component-proportional copy or scan, not a promise that exact semantic slice interning or later observations are O(1).

## Borrowing, rooting and transactional publication

A borrowed stack slice or product view is valid only during its authorized lifetime; it cannot survive arbitrary VM mutation, reentry, heap collection or backing reuse by assumption. For any operation that can allocate, invoke guest code or trigger a safepoint, ensure all source references remain rooted and storage is still valid. If needed stage into rooted scratch or stable backing before releasing the borrow.

When take_parts drains a traced builder, its old fields no longer trace the moved values. Establish their new rooting authority before any possible GC/reentry/safepoint, and retain it through validation, layout/recipe construction and carrier publication. Do not infer safety from Rust ownership alone. Native temporary buffers containing Value or ObjRef require explicit root discipline unless the entire operation is independently proven non-safepoint/non-reentrant.

Construct/encode into private unpublished storage using 27/36's explicit contribution-to-logical/physical mapping, then publish only after required checks and validated visible type authority are established. Eager recipe instantiation is required where the canonical operation requires it or where deferral would move observable failure. An authenticated stable deferred derivation is allowed under 14/22/24/29, including dynamic carriers and views; no universal eager exact-type interning requirement is introduced. This distinction preserves the O(1) view contract. Cleanup must release scratch/ownership on error, cancellation and unwind without invalidating already published values. A reserved label placeholder is not a completed guest field. If a direct transfer path cannot prove these constraints, use the ordinary checked construction path.

## Registry and scratch reuse

Reuse existing shape/layout/anonymous descriptor registries. Canonical keys preserve ordered exact Symbols, lane counts, layout representations and exact runtime type authority as appropriate. Reuse a validated recipe's stable registry entry under the complete relevant environment; a generic instantiation or dependency revision may change exact type without changing physical layout. Do not cache a result keyed only by arity or source range.

Bounded per-frame scratch or small inline assembly may reduce allocation for small dynamic argument lists. Thresholds are tuning policy, not language semantics. Qualify nested builder use, exception cleanup and native reentry before scratch reuse; no global reusable buffer that aliases concurrently live activations. Clear traceable old slots when required, maintain frame high-water limits and checked operand capacity. A scratch cache must not retain arbitrary dead roots indefinitely.

For a known static shape, bypass dynamic label indexing and builder creation only with checked exact labels and source-order/failure proof. Computed labels that are normatively known still preserve required evaluation. For runtime unknown expansions preserve reserve/append order and duplicate detection. Do not choose a label acceleration policy that sorts the visible labeled lane.

## Counter and measurement contract

Extend existing product/observability counters at actual dynamic boundaries. Suggested metric families (names are not fixed):

- Root, view, metadata carrier and builder allocations; ProductWords inline/heap and bytes.
- Component encoding, logical reads, physical copies, label checks/index builds, shape/layout/descriptor lookup/registration.
- Scalar/virtual count and slot fast paths, fused view/window/metadata operations, realization and dense materialization reasons, cache reuse if implemented.
- Rest capture allocation/forwarding, staging/copy bytes, metadata acquisition and element reification.
- Compiler decisions and rejection reasons, planner work and frame/scratch high-water.

Avoid double counting a single event across wrapper and kernel; document counter units and boundaries. Counter instrumentation must not force realization or alter escape/lifetime behavior. Run physical qualification with ordinary uninstrumented source (no observation directives forcing Value escape), and separate counter-enabled runs from feature-off/release timing where appropriate. Compare equivalent binaries/Universe, mode configuration, workload and output; distinguish warm/cold, allocation count from retained bytes, and dynamic measurements from planned decisions. No absolute speedup is ratified here.

The existing fixture optimization README is the initial protocol; spec 42 owns mandatory positive eligibility witnesses and comprehensive performance certification. Direct buffer-transfer variants beyond required work elimination remain optional unless explicitly selected and qualified. Qualify small and large shapes, both lanes, repeated slices, fixed/expanded calls, rest forwarding and metadata. Include GC pressure, retained-root workloads, host allocator and guest allocation distinctions. Only promote a transfer/storage optimization after demonstrating correctness and net benefit for its target workload, without a material regression in ordinary fixed calls.

## Qualification

Require source/runtimeType/effect parity and hostile input tests for drained builder with pending/mismatched labels, duplicate-before-payload behavior, capacity and offset overflow, invalid layout/recipe, root lifetime and overlapping transport. Exercise both inline and heap word layouts, arbitrary-precision Int and reference-bearing payloads, nested products, Unit, repeated view/forward and escape, exception/nonlocal cleanup and GC stress.

Compare baseline and each selected path for actual allocation and encoding/copy counts. A passing compiler decision counter, absence of BuildStaticTuple in one disassembly, or move of a Vec does not establish elimination of all allocation. No performance or storage-transfer implementation is claimed by this specification.
