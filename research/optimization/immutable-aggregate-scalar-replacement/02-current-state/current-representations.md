# Current representations — M2 audit checkpoint

## Semantic versus physical identity

The normative product model separates exact semantic Data identity from physical representation. DataConstructionLoweringSpec carries constructor identity, RuntimeTypeRecipe, ProductLayoutSpec and argument/component maps. Runtime descriptor binding can specialize the physical layout without changing the semantic owner or exact type.

ProductLayoutSpec is a list of ProductComponentSpec { logical_index, repr }. build_layout computes dense word offsets. This specification is the ordinary logical/physical baseline, but Data descriptors can receive runtime representation overrides.

## Represented Data components

get_or_bind_data_descriptor installs Data storage representations and calls compose_represented_data_layout. That routine consults the runtime storage representation registry by (Data declaration, component ordinal), instantiates each representation's Physical type, maps it to the product slot and constructs a physical layout with overrides. The descriptor then records represented_slots separately.

This means a source compiler VirtualShapePlan is a logical-value plan, not a complete description of eventual physical backing. It cannot infer the final runtime representation merely from ProductLayoutSpec.

Canonical construction handles represented slots by:
- mapping logical constructor arguments to component slots;
- invoking StorageRepresentation.initialize through normal callable activation for each represented component;
- checking the returned value has the exact Physical type;
- storing the physical values in ProductStorage;
- allocating the final DataObject.

Canonical projection of a represented slot creates a load-only StorageCell and invokes StorageRepresentation.read. Ordinary slots return their Value directly.

## Virtual representation

Current LANG005 virtual products retain logical component Values in frame slots. Direct scalar projection returns the logical leaf with GetLocal. This is intentionally distinct from reading raw physical product words.

emit_virtual_materialization reconstructs the canonical constructor arguments and emits ConstructData. Consequently, if the descriptor has represented slots, rematerialization re-enters runtime representation initialization rather than synthesizing ProductStorage directly.

This matches the existing T0025 design rule: virtual leaves represent logical values; materialization must execute canonical representation initialization; raw represented storage is not a legal bridge.

## Open semantic boundary

StorageRepresentation methods are ordinary runtime methods and can raise ordinary runtime errors; the implementation also permits arbitrary Telos method bodies. Physical representation itself is not semantic Data identity and layout slots may be virtualized when unobservable. The precise optimization contract for side effects/error timing of initialize/read when backing storage is eliminated is not yet stated explicitly enough in the inspected product/attribute specifications.

IASR must not invent this rule. Before broader sinking or deletion of represented storage, establish one of:
1. representation initialize/read effects are explicitly non-observable implementation effects and may disappear with eliminated storage; or
2. their effects/timing are observable obligations and virtual execution must reproduce them.

Current T0025 prose assumes delayed materialization can retain logical leaves and run initialization when materialization actually occurs. Treat that as planning intent, not a substitute for normative semantic authority.

## Residual physical costs

Even successful aggregate scalar replacement currently leaves universal Value traffic, frame locals, scratch reservation/release and bytecode dispatch. Materialized positive-arity Data still allocates Object::Data(Box<DataObject>) after ProductStorage creation. Native slot proofs and typed locals are therefore separate later optimization dimensions.

## Physical word/storage cost

Value is exactly two u64 words (16 bytes). ProductSlotRepr uses one u64 word for Int64, Float64, Bool and Symbol, and two words for a generic Value. ProductLayout packs these slots densely and records only Value word offsets for precise tracing.

ProductStorage has two backing modes:
- Inline: up to two u64 words embedded in ProductWords;
- Heap: more than two words stored in Box<[u64]>.

Positive-arity Data then wraps ProductStorage in DataObject { descriptor, storage } and the Object enum stores Data(Box<DataObject>). Consequently a materialized small product can avoid a secondary ProductWords allocation while still paying the boxed DataObject allocation and guest heap arena insertion. A product over two raw words adds the boxed word-slice allocation.

Current virtual leaves do the inverse trade: every leaf occupies a 16-byte Value stack slot regardless of whether the canonical materialized slot would be an 8-byte native lane. Allocation elimination therefore does not imply a smaller frame footprint. T0148/typed-local work addresses this separate physical issue.

## Existing byte counters are incomplete for Data

HeapCounters.total_allocations/data_allocations count Object arena insertions in Heap::insert. They do not count the Rust Box<DataObject> allocation or ProductWords::Heap backing allocation created before heap insertion.

Likewise estimated_object_bytes starts with size_of::<Object>() and has explicit external-size cases for strings/collections, but Object::Data is currently in the default extra=0 arm. total_estimated_bytes therefore excludes boxed DataObject and any boxed ProductWords payload. It is useful as an arena-oriented estimate, not an exact allocator-byte measure for Data.

For IASR, report at least three distinct quantities:
1. guest DataObject arena insertions;
2. Data-side secondary host allocations (DataObject box and large ProductWords box);
3. requested/estimated bytes, with exact accounting policy stated.

The existing allocation-diagnostics machinery found in canonical-artifact loading is scoped to artifact allocation accounting and is not a runtime Data allocation census.

## Represented-component effect semantics

StorageRepresentation<T> is not a pure metadata adapter in the live language/runtime. Its initialize/read/write members are ordinary Telos callables. The attribute specification explicitly states that current Telos runtime errors remain ordinary runtime semantics and does not add a typed effect row.

Existing runtime tests deliberately prove observable adapter execution. One StorageRepresentation<Int> implementation increments Stats.initCalls/readCalls/writeCalls from initialize/read/write; the assertions check the exact counts. Other representation tests throw from read and verify unwind/revocation behavior. The same representation witness machinery is used by represented Data components: represented Data construction resolves and activates Initialize, while represented component projection resolves and activates Read.

Therefore IASR cannot assume that eliminating physical backing also permits eliminating representation-adapter execution. At minimum, current source permits adapter side effects and exceptions.

For represented Data there are three safe policy choices:

1. conservatively block virtualization/sinking that would remove or reorder required initialize/read executions;
2. preserve equivalent adapter calls at the semantically corresponding construction/projection boundaries even when no physical aggregate survives; or
3. change/clarify the normative StorageRepresentation contract to make some adapter effects optimizer-unobservable, with corresponding validation restrictions.

Until such authority exists, represented components are an effect-sensitive optimization boundary. Logical leaves remain the correct semantic domain, but “logical leaf available” does not by itself prove that bypassing initialize/read is observationally equivalent.
