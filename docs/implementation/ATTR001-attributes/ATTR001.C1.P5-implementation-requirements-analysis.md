---
id: ATTR001.C1.P5-REQ
category: LANG
program: ATTR001
checkpoint: ATTR001.C1
kind: implementation-requirements-analysis
status: READY_FOR_PLAN_AUTHORING
execution_status: BLOCKED_BY_P3_MILESTONE_C
repository: telos-lang/telos
branch: feat-attributes
analyzed_revision: bf9c7dd949f58f828846e452606dc34188b24a20
prepared: 2026-11-21
title: "ATTR001.C1.P5 — Physical Storage Representation and Logical Observation: Implementation Requirements Analysis"
---

# ATTR001.C1.P5 — Physical Storage Representation and Logical Observation

## Implementation Requirements Analysis

## 0. Executive conclusion

P5 is **architecturally well-defined but not yet executable** under the current ATTR001 dependency contract.

The live `feat-attributes` branch is at:

```text
bf9c7dd949f58f828846e452606dc34188b24a20
test(cli): cover conditional version option ownership
```

The current checkpoint still records:

```text
ATTR001.C1.P3 = IN_PROGRESS / PARTIAL / UNVERIFIED
ATTR001.C1.P5 = PROPOSED / NOT_STARTED / UNVERIFIED
```

P3 has progressed since the earlier audit: direct/reflected bilateral caller-surface propagation now has focused passing evidence, but P3 remains incomplete because constrained generic bilateral coverage and the T2/T4/T6 architecture stops remain open. The checkpoint explicitly says:

```text
Do not begin P5 before P3's Milestone C gates pass.
```

That remains technically justified. P5's `StorageRepresentation<T>` callbacks are ordinary Telos calls and must inherit the finalized P3 runtime evidence/call architecture rather than inventing a second way to invoke constrained runtime behavior.

The important P5 baseline is already strong:

- semantic target views for storage exist;
- exact `AttributeStorageId` identities exist;
- representation staging exists;
- `FrozenAttributePlan` enforces one representation per logical storage identity;
- `ModuleLoweringSemantics.attribute_representations` already publishes executable representation plans;
- each `AttributeRepresentationLoweringSpec` already contains the representation descriptor and exact initialize/read/write witness recipes;
- the compiler intentionally rejects plans with representations via `AttributeRepresentationLoweringUnimplemented`;
- `StorageCell<P>.load` and `.store` exist at the Universe surface but the native primitives still return `unavailable()`.

So P5 does **not** need to invent attribute representation semantics. Its job is to turn a complete semantic/executable plan into safe runtime physical storage.

The most important requirement discovered by the live-source audit is stronger than the current P5 plan states:

> **For data products, physical representation changes the authoritative physical `ProductLayout`, not merely the `Value` stored in an existing logical-type-derived slot.**

Today `ProductStorage` is word-packed according to `ProductLayout` and `ProductSlotRepr`. Data lowering derives each slot representation from the logical component type `T`. P5 deliberately introduces a distinct physical type `P = Rep::Physical`. Therefore a represented data component must have a physical layout derived from `P`, while all source type identity, reflection, decomposition, equality, hashing, constructor signatures and semantic component identity remain defined by `T`.

This is also a GC requirement. `ProductLayout` controls how raw storage words represent and trace `Value`-capable payloads. A mismatch between logical `T`-derived layout and actual physical `P` can become memory-unsafe even if simple reads happen to appear correct.

The P5 implementation plan should therefore be authored around five hard architectural obligations:

1. **logical and physical storage schemas remain distinct;**
2. **physical layout is derived from the exact specialized `P`;**
3. **all source-visible observation routes through logical `T` gateways;**
4. **`StorageCell<P>` is the only scoped authority for raw physical access;**
5. **representation callbacks execute through the ordinary finalized Telos call/control machinery.**

---

# 1. Purpose of P5

P5 closes ATTR001 Milestone D.

It implements the runtime meaning of:

```telos
trait StorageRepresentation<T> {
  type Physical

  initialize(_ logical: T) -> Self::Physical
  read(_ cell: StorageCell<Self::Physical>) -> T
  write(_ cell: StorageCell<Self::Physical>, _ value: T) -> Unit
}
```

for supported stored properties and data components.

The observable contract is:

```text
logical declaration state
        T
        │
        │ initialize/read/write
        ▼
physical representation
        P
```

The representation may change:

- physical slot type;
- physical product slot width;
- physical GC tracing;
- hidden physical maintenance state inside identity-bearing class storage.

It may **not** change:

- source signature type;
- field/component semantic identity;
- constructor contract;
- reflection type identity;
- decomposition contract;
- equality law;
- hashing law;
- data value semantics.

P5 completes only when physical `P` is real runtime storage while the language continues to observe logical `T`.

---

# 2. Dependency and entry requirements

## 2.1 Hard dependency on P3

P5 implementation must not begin until P3 is truthfully:

```text
IMPLEMENTED / FOCUSED_TESTED
Milestone C source-runtime = COMPLETE
```

P5 must consume—not redesign—the following P3 outcomes:

```text
ordinary dispatch selects once
DeclarationInvocation.proceed() resumes the frozen continuation cursor
DeclarationInvocation.forward() performs a fresh send
actual caller surface S is per call
selected constrained target evidence is compiler-certified
bilateral orientations preserve independent call-site evidence
dynamic tier wraps implementation tier
rest mediation uses the accepted Arm Pack/runtime contract
class-wide mediation uses frozen semantic publication
dynamic hidden state is application-scoped
schema 14 and bytecode ABI 7 remain stable
```

If any of these semantics change during P3 completion, P5 requirements must be mechanically reconciled before implementation.

P5 must not fix P3 deficiencies by:

- performing runtime trait proof search;
- introducing a second call-environment mechanism;
- bypassing ordinary call selection;
- adding representation-specific dispatch semantics.

## 2.2 Current P3 caveat

At the analyzed revision, P3 is still partial.

The checkpoint records that bilateral direct/reflected caller-surface propagation now passes focused regression coverage, but G2 remains incomplete pending constrained generic bilateral coverage. It also retains the existing T2/T4/T6 architectural stops:

```text
T2 — selected-target recipe/evidence availability at forwarding route admission
T4 — runtime open-rest Pack contract
T6 — descendant-preserving class-wide publication closure
```

P5 plan authoring may proceed now. P5 execution may not.

---

# 3. Live implementation baseline

## 3.1 Semantic representation identity already exists

The canonical logical storage identity is already represented by `AttributeStorageId`.

The accepted storage categories are fundamentally:

```rust
AttributeStorageId::Field(FieldId)
AttributeStorageId::DataComponent(DataComponentId)
```

`FieldId` carries owner and dispatch side, so instance and class-side storage are not collapsed by identity.

This identity must remain the P5 semantic key.

P5 must not replace it with:

```text
field name
selector text
runtime slot number
receiver class + offset
```

Those are physical/runtime coordinates, not semantic identity.

## 3.2 Target views already preserve logical `T`

Semantic staging already forms storage target views from canonical declaration products:

```text
Field
    → StorageTarget<R,T>

Stored property
    → MutablePropertyTarget<R,T>
       then StorageTarget<R,T>

Data component
    → DataComponentTarget<R,T>
       then StorageTarget<R,T>
```

The target type is built from logical `T`.

That is correct and must remain unchanged after P5.

Physical `P` is not a replacement semantic target type.

## 3.3 Transaction-level representation exclusivity already exists

`AttributeEffect::Represent` is already part of the compiler-issued staged effect model.

`FrozenAttributePlan` already validates that an exact logical storage target receives at most one physical representation.

P5 must preserve this as the unique conflict authority.

Runtime installation must reject impossible duplicate materialization as an internal/invariant violation; it must not create a second user-visible conflict policy.

## 3.4 Executable representation plans already exist

The live lowering product is:

```rust
pub struct AttributeRepresentationLoweringSpec {
    pub application: AttributeApplicationId,
    pub range: SourceRange,
    pub storage: AttributeStorageId,
    pub representation: Arc<StaticConstantRuntimeDescriptor>,
    pub evidence: StagedCallEvidence,
    pub initialize_witness: AttributeProtocolWitnessLoweringSpec,
    pub read_witness: AttributeProtocolWitnessLoweringSpec,
    pub write_witness: AttributeProtocolWitnessLoweringSpec,
}
```

This is the executable source of authority.

P5 must consume this product directly.

It must not rediscover `StorageRepresentation<T>` conformance at runtime.

The implementation already gives P5:

```text
exact application identity
exact storage identity
static representation value recipe
exact initialize requirement witness recipe
exact read requirement witness recipe
exact write requirement witness recipe
```

The main missing runtime fact is the exact materialized associated `Physical = P`, plus the runtime storage/layout mapping derived from it.

## 3.5 The compiler barrier is intentionally still active

Class compilation currently contains:

```rust
if plan.has_representations() {
    return Err(
        CompilerError::AttributeRepresentationLoweringUnimplemented(range)
    );
}
```

This barrier is correct.

It must remain until the runtime path is complete for every storage target P5 claims to support.

Removing it early would expose raw logical storage paths that currently have no representation mediation.

## 3.6 `StorageCell<P>` surface exists but runtime authority does not

The native primitives currently behave as:

```rust
#[primitive(StorageCell, "load")]
fn storage_load(...) {
    Err(unavailable().into())
}

#[primitive(StorageCell, "store(_)")]
fn storage_store(...) {
    Err(unavailable().into())
}
```

There is currently no runtime cell payload carrying:

- storage locator;
- representation runtime identity;
- exact physical type;
- access mode;
- activation token;
- revocation/lifetime state.

Implementing this is one of the core P5 tasks.

## 3.7 Class storage is currently raw

Current field bytecodes read and write directly:

```text
GetField(slot)
    → InstanceObject.slots[slot]
    → or ClassObject.static_slots[slot]

SetField(slot)
    → write directly to that slot
```

`GetFieldChecked` adds uninitialized-field diagnostics but still reads the raw slot.

There is no representation lookup or logical conversion.

P5 must preserve this raw fast path for unrepresented storage and branch to the logical representation gateway only when the slot is represented.

## 3.8 Data construction is currently raw logical-to-product storage

`ConstructData` currently:

```text
evaluates constructor arguments
drains logical component Values
resolves RuntimeDataDescriptor
calls construct_data_value_with_mapping
builds ProductStorage::from_values(...)
allocates DataObject
```

There is no representation initialization phase.

For represented data components, P5 must interpose `Rep.initialize(T) -> P` before the product is published.

Because `initialize` is an ordinary Telos call, this conversion cannot be implemented as a purely synchronous helper.

## 3.9 Data reads are currently synchronous physical reads

`GetDataComponent` and related helpers ultimately read:

```rust
ProductStorage::load_component(...)
```

and return that `Value`.

That is correct only while logical and physical representations coincide.

After P5, the runtime must distinguish:

```text
raw physical product-slot read
versus
logical data-component read
```

Source-visible operations must use the logical path.

---

# 4. Critical physical-layout requirement

## 4.1 Current ProductStorage model

`ProductStorage` is not a generic `Vec<Value>`.

It stores raw words:

```rust
pub struct ProductStorage {
    layout: ProductLayoutId,
    words: Box<[u64]>,
}
```

and each component is interpreted according to:

```rust
ProductSlotRepr::Int64
ProductSlotRepr::Float64
ProductSlotRepr::Bool
ProductSlotRepr::Symbol
ProductSlotRepr::Value
```

`store_component` validates and encodes according to the chosen slot representation.

`load_component` decodes according to the same layout.

Therefore the `ProductLayout` is part of the actual physical representation contract.

## 4.2 Current data layouts are derived from logical component types

Data lowering currently derives `ProductComponentSpec.repr` from semantic component type knowledge.

Conceptually:

```rust
repr = project_slot_repr_type(component_logical_type)
```

This assumes:

```text
logical type == physical storage type
```

P5 intentionally invalidates that assumption.

## 4.3 Required P5 split

For every represented data component there must be two distinct facts:

```text
LOGICAL SCHEMA
    DataComponentId
    logical type T
    source constructor/decomposition identity
    reflection type
    Eq/Hash type

PHYSICAL SCHEMA
    exact specialized Physical type P
    ProductSlotRepr for P
    physical word width
    physical word offset
    GC tracing shape
```

`DataComponentId` continues to identify the logical component.

`ProductLayout` continues to describe the physical product.

P5 must never overwrite the logical component type with `P`.

## 4.4 Physical layout must be derived from exact specialized `P`

For a represented component:

```text
T
│
│ StorageRepresentation<T>
▼
P = Rep::Physical
│
▼
physical slot representation
```

The physical slot representation must be determined from `P`, not from `T`.

Examples:

```text
logical Timestamp
physical Int
    → physical slot must follow Int representation policy

logical Wrapper
physical Float
    → physical slot must follow Float representation policy

logical Int
physical SomeReferenceType
    → physical slot must be Value/reference-capable and traced
```

A T-derived physical layout is invalid.

## 4.5 This is a memory-safety requirement

Because `ProductStorage` contains raw words, GC must know which physical slots may encode object references.

A mismatch can produce two classes of failure.

### Reference lost

```text
logical T projects to non-reference slot
physical P is a reference-bearing Value
```

If the layout is still derived from T, GC may fail to trace the physical reference.

### Arbitrary bits traced as Value

```text
logical T projects to Value slot
physical P is Float64/Int64
```

If the runtime treats raw physical bits as a full `Value`, invalid object-like bits may enter tracing.

Therefore:

> **The exact physical layout and GC tracing model must be derived from the physical representation actually stored.**

This is a P5 acceptance invariant.

---

# 5. Generic and specialized physical layouts

## 5.1 Generic `Physical` is not always one global concrete type

Consider:

```telos
data Box<T>(
  @Represent value: T
)
```

The selected representation may have a `Physical` type that depends on the exact specialization.

P5 must not assume that one declaration has one globally fixed physical product layout.

The current data runtime already supports specialization-specific construction through runtime type recipes and exact descriptors. P5 should build on that architecture.

## 5.2 Required generic flow

The conceptual flow should be:

```text
semantic component
    DataComponentId
    logical T template
    representation plan
    checked StorageRepresentation evidence
            │
            ▼
runtime specialization
    exact T
    exact representation specialization
    exact Physical P
            │
            ▼
P → ProductSlotRepr
            │
            ▼
specialization-specific physical ProductLayout
```

The representation mapping is still keyed by `DataComponentId`.

The actual physical slot is resolved in the exact runtime product layout.

## 5.3 Do not infer P from runtime returned values

The runtime must never define the physical type by observing what the first `initialize` call happened to return.

The exact `P` must come from checked conformance/associated-type evidence.

A returned value is validated against `P`; it is not the source of truth for `P`.

---

# 6. Runtime representation registry requirements

P5 needs one canonical runtime owner for materialized representation plans.

A reasonable conceptual shape is:

```rust
struct AttributeRepresentationRuntimeRegistry {
    entries: Vec<RuntimeAttributeRepresentation>,
    by_storage: Map<AttributeStorageId, RepresentationRuntimeId>,
}

struct RuntimeAttributeRepresentation {
    application: AttributeApplicationId,
    storage: AttributeStorageId,

    representation: Value,

    logical_type: RuntimeTypeRef,
    physical_type: RuntimeTypeRef,

    initialize_witness: RuntimeWitness,
    read_witness: RuntimeWitness,
    write_witness: RuntimeWitness,
}
```

Exact types and module placement are mechanically flexible.

The following requirements are not.

## 6.1 Materialize once

The static representation value and witness capabilities must be materialized:

```text
eagerly once
or
lazily once
```

per committed representation runtime plan.

They must not be rematerialized for every read/write.

## 6.2 Explicit GC ownership

If the registry retains heap `Value`s or witness objects containing heap roots, GC tracing must explicitly visit them.

An untraced Rust-side map of raw `Value`s is forbidden.

## 6.3 O(1) runtime lookup

Class/data runtime metadata should carry:

```text
none
or
RepresentationRuntimeId
```

per represented slot/component.

Source-visible field/data operations must not scan:

- attached attributes;
- frozen plans;
- representation maps by semantic string;
- trait conformances.

## 6.4 Semantic identity remains available

The runtime entry should retain `AttributeStorageId` for validation/debugging/invariant checks, even if hot paths use a compact ID.

Physical slot numbers must not become the only retained identity.

---

# 7. Class and static layout requirements

## 7.1 Preserve existing field offsets

P5 should not renumber logical field identities merely because a field is represented.

For ordinary class instance storage, the simplest accepted representation remains one physical `Value` slot per logical field.

The contents of that slot change from logical `T` to physical `P`.

This avoids structural layout churn for class fields.

## 7.2 Represented slot metadata

`ClassLayout` currently has:

```text
field_slots
field_count
hidden_attribute_slots
static_field_slots
static_field_count
immutable slot metadata
```

P5 must add or associate representation metadata sufficient for O(1):

```text
instance field slot → optional RepresentationRuntimeId
static field slot   → optional RepresentationRuntimeId
```

The exact storage may be:

- parallel arrays;
- sparse map;
- compact representation map;
- descriptor-owned table.

It must be deterministic and inheritance-safe.

## 7.3 Inheritance

A represented base field accessed through a subclass receiver must still use the base field's representation plan.

Subclass layout construction must preserve inherited representation metadata exactly as it preserves inherited field offsets.

P5 must test:

```text
Base represented field
Subclass instance
read/write through inherited field
```

without duplicating or reselecting the representation.

---

# 8. StorageCell<P> capability requirements

## 8.1 StorageCell is not an address object

A valid cell must be impossible to construct in Telos code.

A cell is a VM-issued capability for one live representation callback activation.

Its private runtime payload should conceptually include:

```text
activation token
representation runtime ID
exact physical type P
raw storage locator
access mode
```

## 8.2 Storage locator categories

At minimum P5 needs internal locators for:

```text
instance field
static/class field
data component/product slot
```

For example:

```rust
enum AttributeStorageLocator {
    InstanceField { object: ObjRef, slot: u16 },
    StaticField { class: ClassId, slot: u16 },
    DataComponent { object: ObjRef, slot: u32 },
}
```

Exact types are flexible.

The locator is private runtime state and not reflective source state.

## 8.3 Activation-scoped authority

A cell remains authorized only while its issuing `initialize`/`read`/`write` activation is live.

If user code stores a cell and tries to use it later:

```text
cell.load
cell.store(...)
```

the operation must fail deterministically.

Receiver existence is not enough to authorize the cell.

The runtime should use a generation-bearing/token identity analogous to other VM continuation/frame capabilities rather than a global boolean.

## 8.4 Access modes

P5 needs at least:

```text
LoadOnly
LoadStore
```

A data `read` callback receives `LoadOnly`.

Identity-bearing mutable class storage may receive `LoadStore`.

This prevents a data representation from introducing hidden mutable identity through `read`.

## 8.5 Raw load

`StorageCell.load` must:

1. validate native cell object;
2. validate live activation token;
3. validate representation identity;
4. locate raw physical storage;
5. load raw `P`;
6. check runtime membership in exact `P`;
7. return `P`.

It must never call the logical field/data getter.

Otherwise:

```text
Rep.read
  → cell.load
  → logical read
  → Rep.read
```

would recurse.

## 8.6 Raw store

`StorageCell.store(P)` must:

1. validate cell/token;
2. require `LoadStore`;
3. validate argument against exact `P`;
4. perform raw physical store;
5. return `Unit`.

Data `LoadOnly` cells must reject `store`.

---

# 9. Representation callback execution requirements

`initialize`, `read`, and `write` are ordinary Telos methods.

They may:

- enter Telos bytecode frames;
- call arbitrary legal Telos methods;
- raise;
- yield/suspend;
- trigger GC;
- use generic/conformance evidence;
- execute nested represented storage accesses.

P5 must therefore enter them through the ordinary finalized runtime call machinery inherited from P3.

It must not:

- call a private synchronous evaluator;
- run a nested VM loop that bypasses control transfer;
- special-case only native callbacks;
- re-run semantic proof search.

The representation system needs explicit VM control states/continuations.

---

# 10. Class field initialization semantics

## 10.1 First logical assignment

A represented physical slot begins in an unreadable/uninitialized state.

The first logical value `T` is installed through:

```text
T
↓
Rep.initialize(T)
↓
P
↓ validate P
raw store P
↓
slot becomes readable
```

The runtime must not write `T` into the physical slot first.

## 10.2 Atomic initialization

If `initialize`:

- raises;
- non-locally exits;
- fails type validation;
- otherwise aborts;

the slot must remain unreadable/uninitialized.

No partially accepted physical value is published.

## 10.3 Subsequent mutation

For supported mutable class storage, subsequent source assignment:

```text
field = logical_T
```

must execute:

```text
Rep.write(cell<P>, logical_T)
```

and validate its `Unit` result.

The logical assignment expression's language semantics must remain unchanged.

---

# 11. Class field read semantics

For a represented field:

```text
GetField
↓
lookup optional RepresentationRuntimeId
↓ represented
validate raw slot initialized
issue StorageCell<P>
invoke Rep.read(cell)
↓
validate returned value : T
invalidate cell activation
return logical T
```

For an unrepresented field:

```text
GetField
↓
current direct raw slot path
```

The unrepresented path must remain the common fast path.

---

# 12. Static/class-side storage

`FieldId` already carries dispatch side, so there is no identity-level reason to invent a second representation system for static storage.

P5 must first classify whether class-side stored fields are currently valid representation targets under semantic staging.

Two acceptable outcomes exist.

### Already legal

Then P5 must implement static represented storage using:

```text
ClassObject.static_slots
+
same RuntimeAttributeRepresentation
+
same StorageCell abstraction
```

### Not currently legal

Then P5 must preserve that restriction and document it as a target-scope boundary.

P5 must not widen semantic target categories merely because the runtime could technically support them.

---

# 13. Data construction requirements

## 13.1 Constructor arguments remain logical T

Source constructors continue to accept logical component values.

Representation is a post-evaluation physicalization step.

The compiler must not rewrite constructor signatures to `P`.

## 13.2 Conversion order

Constructor argument evaluation order remains whatever the existing compiler guarantees.

After all logical arguments have been evaluated and mapped to canonical components, representation initialization must proceed in one deterministic order.

The recommended order is canonical declaration/logical component order.

The chosen order must be documented and tested because representation callbacks are ordinary Telos calls and can be observable.

## 13.3 Staged asynchronous build

Because `initialize` may suspend/raise, data construction needs a VM control record retaining:

```text
data construction descriptor
logical component values
current component index
already initialized physical values
pending representation identity
exact runtime specialization
```

Conceptually:

```rust
AttributeDataRepresentationBuild {
    descriptor,
    logical_components,
    physical_components,
    next_component,
    ...
}
```

The exact name is flexible.

## 13.4 No partially published DataObject

A `DataObject` must be allocated/published only after every represented component has successfully produced a valid physical `P`.

Failure must discard the transient build state.

Do not:

```text
allocate DataObject
then mutate its components one by one
```

That would introduce identity-sensitive partial state into data construction.

---

# 14. Representation-aware ProductLayout requirements

This is the most important addition to the existing P5 plan.

## 14.1 Data construction cannot reuse a T-derived layout blindly

Before:

```text
logical T
↓
project_slot_repr_type(T)
↓
ProductLayout
↓
store T
```

After P5, for represented components:

```text
logical T
↓
StorageRepresentation<T>
↓
Physical P
↓
project_slot_repr_type(P)
↓
physical ProductLayout
↓
store P
```

Unrepresented components continue to use their logical type as their physical type.

## 14.2 Physical layout composition

For one exact data specialization:

```text
component 0
    represented? no
    physical type = T0

component 1
    represented? yes
    physical type = P1

component 2
    represented? no
    physical type = T2
```

the physical layout is formed from:

```text
[T0, P1, T2]
```

while semantic/reflection component types remain:

```text
[T0, T1, T2]
```

This dual schema must be explicit.

## 14.3 ProductLayout registry remains physical authority

P5 should retain the existing product-layout/storage substrate.

It should not add a second representation-specific storage format.

Instead it should produce the correct physical `ProductLayoutSpec` and continue to use:

```text
ProductLayoutRegistry
ProductLayout
ProductStorage
```

for actual storage.

## 14.4 Specialized layouts

For generic data, the exact representation-aware layout may be specialization-dependent.

The runtime descriptor/cache key must therefore include the exact type specialization already used by the data runtime.

P5 must not cache one represented physical layout for all generic applications unless exact evidence proves the layouts identical.

---

# 15. Data logical read requirements

A source-visible component read must return logical `T`.

For represented components:

```text
DataComponentId
↓
exact RuntimeDataDescriptor
↓
specialization-local physical slot
↓
RepresentationRuntimeId
↓
issue load-only StorageCell<P>
↓
Rep.read(cell)
↓
validate T
↓
return T
```

Raw `ProductStorage::load_component` remains an internal physical primitive.

It is not the source-visible component read after P5.

---

# 16. `GetDataProductSlot` classification requirement

`GetDataProductSlot` is particularly important because it looks like a raw product-layout operation.

P5 T1 must classify every caller.

If it is used by:

- pattern decomposition;
- equality;
- hashing;
- reflection;
- user-visible component access;

those consumers must migrate to logical component reads.

If it is only used by implementation-internal physical operations, it may remain raw.

The implementation plan must not assume `GetDataComponent` is the only observation path.

---

# 17. Logical observation census requirement

Before production representation code is enabled, P5 must build a complete table:

| Logical operation | Current raw implementation | P5 logical gateway | Physical access still allowed? |
|---|---|---|---|
| instance field read | `InstanceObject.slots` | represented field read | only StorageCell |
| instance field write | `InstanceObject.slots` | represented field write | only StorageCell |
| static field read | `ClassObject.static_slots` | represented static read | only StorageCell |
| static field write | `ClassObject.static_slots` | represented static write | only StorageCell |
| data constructor | `ProductStorage::from_values` | representation-aware staged build | final physical store |
| data component read | `ProductStorage::load_component` | represented component read | raw helper only |
| pattern/decomposition | audit required | logical component read | no |
| derived Eq | audit required | logical component read | no |
| derived Hash | audit required | logical component read | no |
| reflection type | semantic type metadata | unchanged T | no P exposure |
| reflection value/decomposition | audit required | logical read | no |
| internal GC | physical storage | none | yes |
| StorageCell.load/store | none today | raw capability | yes |

This census is a hard precondition for guard removal.

---

# 18. Equality requirements

A represented data value must compare according to logical component values.

It must never compare:

```text
raw P
ProductStorage words
representation object identity
StorageCell identity
```

as a substitute for logical equality.

The required semantic path is:

```text
logical component T
↓
ordinary Telos equality law
```

If two different physical encodings produce equal logical `T`, the data values must behave according to the logical equality law.

---

# 19. Hashing requirements

Hashing must remain consistent with equality.

Therefore represented data hashing must consume logical `T`, not physical `P`.

A representation must not alter map/set key semantics merely by changing backing storage.

If logical equality can treat two physical encodings as equal, their hashes must also be equal.

---

# 20. Purity/reentrancy design boundary

The public `StorageRepresentation.read` method is an ordinary Telos method and is not intrinsically declared pure.

For identity-bearing class storage, this is compatible with allowing `read` to perform hidden physical maintenance through a `LoadStore` cell.

For data, the value model is stricter.

P5 must enforce:

```text
data read cell = LoadOnly
```

If correct data equality/hash/decomposition would require physical mutation from `read`, that is not a routine implementation problem.

It is a specification/value-semantics conflict and must trigger STOP/CONSULT.

P5 must not silently introduce mutable hidden data identity.

---

# 21. GC requirements

## 21.1 Runtime representation roots

The runtime representation registry must trace:

- materialized representation object `Value`;
- any heap-bearing witness/runtime evidence state;
- transient callback/control values.

## 21.2 StorageCell roots

A live cell must keep its physical storage owner reachable while the callback is executing.

This includes:

- instance object;
- class object where necessary;
- data object;
- any representation-owned state.

An escaped stale cell may remain a heap object but must carry no valid authority after token revocation.

## 21.3 ProductStorage physical tracing

The GC trace of represented data must follow the physical `ProductLayout`, because that layout describes the actual stored `P`.

It must not infer tracing from logical component type `T`.

## 21.4 Control-state roots

Representation initialization/read/write continuation phases must root every transient logical and physical value required after nested Telos calls return.

---

# 22. VM control-phase requirements

P5 should add explicit control states conceptually equivalent to:

```text
AttributeRepresentationInitialize
AttributeRepresentationRead
AttributeRepresentationWrite
AttributeDataRepresentationBuild
```

Exact naming and decomposition are mechanically flexible.

The important properties are:

- callback entered using ordinary VM call machinery;
- expected logical/physical result types retained;
- storage locator retained;
- active cell token retained/revoked;
- abrupt exits revoke token;
- successful initialize publishes P only after validation;
- data build resumes the next component deterministically.

Existing attribute control phases such as:

```text
AttributeLayoutSlotInit
AttributeHiddenSlotInit
AttributeForwardResult
```

are useful implementation precedents.

---

# 23. Fast-path requirements

P5 must not impose attribute overhead on every storage operation.

For unrepresented class fields:

```text
GetField / SetField
```

should retain the current direct behavior after one cheap representation check or layout distinction.

For unrepresented data components:

```text
ProductStorage load
```

should remain direct.

P5 must not:

- scan attribute metadata per access;
- materialize representation descriptors per access;
- perform trait lookup per access;
- allocate StorageCell for unrepresented storage.

---

# 24. Compiler/lowering requirements

## 24.1 Preserve logical semantic signatures

No semantic `FieldSignature` or `DataComponent` declared type becomes `P`.

## 24.2 Publish exact physical-type evidence

The executable representation plan must make it possible to derive/materialize exact `P` without runtime guessing.

If `AttributeRepresentationLoweringSpec` does not currently retain enough associated-type information to materialize `P`, P5 must extend the lowering product.

That extension must still be compiler-certified and deterministic.

## 24.3 Publish physical layout recipes for data

For represented data components, semantic lowering/runtime specialization must provide enough information to form:

```text
exact component Physical type
→ ProductSlotRepr
→ physical ProductLayoutSpec
```

This may be represented as:

- a physical type recipe per represented component;
- a representation-aware data-layout recipe;
- an exact runtime representation descriptor referenced by the data descriptor.

The plan may choose the cleanest internal shape, but the logical/physical split is mandatory.

---

# 25. Artifact boundary

P5 owns source execution semantics.

It does **not** own persistence of representation plans through semantic or executable artifacts.

P7 owns:

- persisted representation recipes;
- relocation/materialization from artifacts;
- provenance reflection;
- source/incremental/artifact equivalence;
- final schema certification.

P5 must therefore avoid stabilizing a portable artifact encoding prematurely.

However, the in-memory runtime model should be designed so P7 can persist recipes rather than live runtime state.

Never persist:

```text
live StorageCell
activation token
heap pointer
raw runtime registry ID as semantic identity
```

---

# 26. Reflection boundary

Existing reflection must continue to report logical `T`.

P5 does not expose physical `P` through ordinary field/component reflection.

Public representation provenance or physical representation descriptors belong to P7 unless already explicitly required by current specs.

P5 must not accidentally leak:

- physical offset;
- `ProductSlotRepr`;
- raw P;
- StorageCell;
- internal representation runtime ID.

---

# 27. Required implementation work packages

The following is the recommended dependency order for the eventual P5 implementation plan.

## P5-T0 — P3 handoff validation

Before code:

- verify P3 completion;
- read P3 walkthrough/handoff;
- confirm call/witness APIs used by representation callbacks;
- pin branch SHA;
- update P5 baseline.

Exit:

```text
P3 assumptions frozen
```

## P5-T1 — Logical observation census

Audit every source-visible storage read/write/init path.

Produce the canonical operation table.

Classify exact supported target categories.

No representation runtime code should be exposed before this is complete.

Exit:

```text
no unknown logical observation path
```

## P5-T2 — Physical schema and representation runtime registry

Implement:

- `RepresentationRuntimeId`;
- registry/rooting;
- exact materialized logical T / physical P;
- initialize/read/write witnesses;
- field/component → representation mapping;
- represented data physical layout recipe.

This task must explicitly solve:

```text
P → ProductSlotRepr
generic/specialized P → exact ProductLayout
```

before represented data execution is attempted.

Exit:

```text
representation plans materialize exactly once
physical data layout can be computed without source-visible execution
```

## P5-T3 — StorageCell capability

Implement:

- private heap/native payload;
- storage locator;
- activation token;
- access mode;
- `load`;
- `store`;
- stale-cell rejection;
- wrong-P rejection;
- GC tracing.

Exit:

```text
only a live validated callback owns raw storage authority
```

## P5-T4 — Class/static representation gateway

Implement:

- represented initialization;
- represented read;
- represented write;
- uninitialized lifecycle;
- inheritance;
- static support if semantically legal;
- abrupt-exit cleanup.

Keep unrepresented path fast.

Exit:

```text
represented class storage works end-to-end
```

## P5-T5 — Representation-aware data physicalization

Implement:

- exact physical layout formation from represented `P`;
- staged component initialization;
- specialization-aware layout caching;
- all-or-nothing DataObject publication;
- correct GC layout.

Exit:

```text
represented data physically stores P under a P-derived layout
```

## P5-T6 — Logical data read/decomposition gateway

Split raw vs logical data access.

Migrate:

- component access;
- destructuring/pattern paths;
- any source-visible `GetDataProductSlot` users.

Exit:

```text
P cannot leak through ordinary data observation
```

## P5-T7 — Eq/Hash/reflection logical-law closure

Verify and migrate:

- derived data equality;
- hashing;
- reflection-visible values;
- mixed represented/unrepresented data.

Exit:

```text
all logical laws observe T
```

## P5-T8 — GC/lifecycle closure

Stress:

- physical reference only reachable through P;
- replacement of physical reference;
- representation object roots;
- active cells;
- stale escaped cells;
- initialization/read failure cleanup.

Exit:

```text
no physical/reference lifetime hole
```

## P5-T9 — Guard retirement and Milestone D certification

Only now remove or narrow:

```text
AttributeRepresentationLoweringUnimplemented
```

Classify any retained unsupported targets explicitly.

Run the focused P5 matrix.

Produce walkthrough/handoff.

Exit:

```text
ATTR001.C1.P5 = IMPLEMENTED / FOCUSED_TESTED
Milestone D = COMPLETE
```

---

# 28. Coverage requirements

The existing P5 coverage matrix should be retained and expanded with physical-layout-specific cases.

| ID | Requirement |
|---|---|
| CV-01 | class first assignment calls initialize exactly once |
| CV-02 | represented class read returns logical T |
| CV-03 | subsequent class write invokes write |
| CV-04 | initialize failure leaves slot unreadable |
| CV-05 | read failure unwinds and revokes cell |
| CV-06 | escaped StorageCell is stale |
| CV-07 | wrong P passed to cell.store is rejected |
| CV-08 | static represented storage works if semantically legal |
| CV-09 | represented data components initialize in canonical order |
| CV-10 | data read returns logical T and cell is load-only |
| CV-11 | pattern/decomposition sees T |
| CV-12 | equality is logical |
| CV-13 | hash agrees with logical equality |
| CV-14 | mixed represented/unrepresented components preserve logical order |
| CV-15 | generic data resolves exact P |
| CV-16 | represented base field works on subclass receiver |
| CV-17 | physical P-only heap reference survives GC |
| CV-18 | representation runtime state survives GC |
| CV-19 | unrepresented storage stays on fast path |
| CV-20 | reflection still reports T |
| CV-21 | double representation conflict remains rejected |
| CV-22 | data has no logical write after construction |
| CV-23 | physical data slot representation is derived from P, not T |
| CV-24 | generic specializations with different P/layout do not share wrong ProductLayout |
| CV-25 | GC traces physical P layout, not logical T layout |
| CV-26 | raw `GetDataProductSlot` does not leak P into source-visible paths |
| CV-27 | failed represented data initialization publishes no partial DataObject |
| CV-28 | nested represented storage callback re-entry preserves activation/token correctness |

---

# 29. Verification gates

## G0 — P3 dependency gate

Required:

```text
P3 IMPLEMENTED / FOCUSED_TESTED
P3 handoff exists
Milestone C complete
```

## G1 — Runtime representation metadata

Required:

- exact T and P available;
- representation materialized once;
- witnesses materialized once;
- registry rooted;
- O(1) storage mapping;
- generic physical layout recipe available.

## G2 — StorageCell authority

Required:

- live load works;
- legal store works;
- load-only store rejects;
- stale cell rejects;
- wrong P rejects;
- GC retains cell owner during activation.

## G3 — Class storage

Required:

```text
CV-01..08
CV-16
```

plus abrupt exits and inheritance.

## G4 — Data physicalization

Required:

```text
CV-09
CV-14
CV-15
CV-23
CV-24
CV-25
CV-27
```

This gate is not passed merely because `initialize` runs. The stored `ProductLayout` must be physically correct for P.

## G5 — Logical observation/laws

Required:

```text
CV-10..13
CV-20
CV-21
CV-22
CV-26
```

## G6 — Lifecycle and integration

Required:

```text
CV-17
CV-18
CV-19
CV-28
```

plus directly affected existing class/data/attribute tests.

Only then may the representation compiler guard be retired for supported targets.

---

# 30. Performance/resource requirements

No benchmark suite is required for P5 completion, but structural performance evidence is mandatory.

The implementation must show:

```text
unrepresented field read
    → no StorageCell allocation
    → no representation descriptor materialization
    → no attribute scan

represented field read
    → O(1) representation ID lookup
    → one callback activation

unrepresented data component
    → existing direct ProductStorage read

represented data component
    → O(1) representation lookup
    → one logical read callback
```

Representation descriptors and witnesses materialize once.

No receiver-keyed global side table may be used to emulate physical storage.

---

# 31. STOP / CONSULT conditions

Implementation must stop for architectural review if any of the following becomes necessary:

1. logical field/component type must be rewritten from T to P;
2. P cannot be obtained from checked associated-type evidence;
3. generic physical layout requires runtime type guessing;
4. correct data representation requires mutable hidden identity;
5. Eq/Hash can only be implemented from physical P;
6. StorageCell cannot be revocable without public lifetime semantics;
7. callback execution requires a second VM execution kernel;
8. aggregate representation spanning multiple logical storage identities is required;
9. a global receiver→representation-state side table is required;
10. public reflection must expose P before P7;
11. source execution requires artifact schema changes;
12. ProductStorage cannot safely represent the required P under the existing slot-representation model without a material representation-model extension;
13. represented data GC cannot be made authoritative from the physical layout;
14. an invariant must be weakened to pass a test.

---

# 32. Implementation files likely affected

This is an impact map, not a promise that every file changes.

## Semantic/lowering

```text
telos-semantic/src/attribute_staging.rs
telos-semantic/src/attribute_context.rs
telos-core/src/modules/semantic_lowering.rs
```

Likely needs:

- exact physical associated-type recipe if not already recoverable;
- representation-aware data physical layout recipe.

## Compiler/layout

```text
telos-core/src/compiler/attribute_plan.rs
telos-core/src/compiler/lib/class_decl.rs
telos-core/src/compiler/lib/data_decl.rs
telos-core/src/vm/mod.rs
```

Likely needs:

- optional representation ID mapping;
- inheritance propagation;
- late guard retirement.

## Runtime representation/capabilities

```text
telos-core/src/vm/attribute.rs
telos-core/src/primitive/attribute_capability.rs
telos-core/src/vm/control.rs
```

Likely needs:

- registry;
- materialization;
- StorageCell payload;
- activation tokens;
- representation control phases.

## Raw/logical field access

```text
telos-core/src/vm/dispatch.rs
telos-core/src/heap/instance.rs
telos-core/src/heap/class.rs
```

Likely needs:

- represented gateway branch;
- raw helpers;
- initialization lifecycle.

## Data/product

```text
telos-core/src/vm/data.rs
telos-core/src/data.rs
telos-core/src/product/layout.rs
telos-core/src/product/storage.rs
telos-core/src/product/registry.rs
```

Likely needs:

- physical layout derived from P;
- represented data staged build;
- raw/logical component split;
- descriptor mapping.

## GC

```text
telos-core/src/heap/trace.rs
telos-core/src/vm/gc.rs
```

or the current root/tracing owners.

Likely needs:

- representation registry roots;
- StorageCell/control roots;
- physical ProductLayout-driven tracing validation.

## Logical observation owners

To be identified precisely in T1:

```text
data equality
data hashing
pattern/decomposition
reflection value/component access
generated accessors
```

---

# 33. Existing P5 plan amendments required before execution

The current `ATTR001.C1.P5-luna-patch-grade-implementation-plan.md` remains broadly correct, but should be amended before it becomes the execution artifact.

Required changes:

1. update `prepared_against_revision` from the old `0604df3f...` baseline;
2. make G0/P3 completion an explicit pre-execution gate;
3. record the current P3 partial state and bilateral progress;
4. replace the verify-first assumption that "`ProductStorage` can hold arbitrary physical `Value` representation compatible with GC" with the stronger rule:
   - physical layout must be derived from P;
   - ProductStorage remains usable only when its layout encodes P correctly;
5. add exact physical-type materialization to T2;
6. add representation-aware ProductLayout formation to T2/T5;
7. add generic specialization-specific physical layout caching;
8. add GC layout correctness as a memory-safety invariant;
9. explicitly classify `GetDataProductSlot`;
10. extend coverage with CV-23..28 above;
11. require raw/logical data access split before guard removal;
12. require P-derived physical slot representation for every represented component.

---

# 34. Definition of Ready for P5 implementation

P5 is ready to execute only when all of these are true:

- [ ] P3 is `IMPLEMENTED / FOCUSED_TESTED`;
- [ ] P3 walkthrough exists;
- [ ] P3 handoff exists;
- [ ] P3 target-evidence semantics are frozen;
- [ ] P3 constrained generic bilateral evidence is closed;
- [ ] P3 dynamic rest/class-side/class-wide scope is finalized;
- [ ] the P5 plan is rebased to the post-P3 head;
- [ ] T1 logical observation census is scheduled as the first implementation task;
- [ ] exact `Physical = P` materialization strategy is specified;
- [ ] represented data layout is explicitly P-derived;
- [ ] generic represented data specialization/layout strategy is specified;
- [ ] StorageCell activation-token strategy is specified;
- [ ] no artifact-schema work is required for source execution.

---

# 35. Definition of Done for P5

P5 is complete only when:

- [ ] every supported represented class field physically stores P;
- [ ] every supported represented data component physically stores P;
- [ ] represented data ProductLayout is derived from P, not T;
- [ ] generic specialization produces the correct exact physical layout;
- [ ] first logical assignment invokes initialize;
- [ ] initialize failure publishes nothing readable;
- [ ] logical class read invokes read;
- [ ] logical class mutation invokes write;
- [ ] data read invokes read with a load-only cell;
- [ ] data exposes no logical write path;
- [ ] StorageCell is VM-issued and activation-scoped;
- [ ] escaped StorageCell is inert;
- [ ] wrong P is rejected;
- [ ] raw access cannot recursively re-enter representation dispatch;
- [ ] patterns/decomposition observe T;
- [ ] equality observes T;
- [ ] hashing observes T;
- [ ] reflection continues to expose T;
- [ ] physical P-only references are traced correctly;
- [ ] representation runtime objects/witnesses are rooted;
- [ ] nested representation callbacks survive GC/control transfer;
- [ ] inherited represented fields work on subclass receivers;
- [ ] unrepresented storage retains its fast path;
- [ ] double representation remains rejected;
- [ ] every raw source-visible observation route is eliminated or classified;
- [ ] `AttributeRepresentationLoweringUnimplemented` is removed only for proven supported targets;
- [ ] focused P5 coverage passes;
- [ ] P5 walkthrough exists;
- [ ] P5 handoff exists;
- [ ] artifact persistence remains explicitly deferred to P7.

At that point:

```text
ATTR001.C1.P5 = IMPLEMENTED / FOCUSED_TESTED
Milestone D = COMPLETE
```

P7 may then treat the runtime representation plan, logical/physical boundary and source behavior as stable inputs for artifact persistence and provenance reflection.

---

# 36. Final architectural summary

P5 should be implemented as a **logical-observation layer over physically represented storage**, not as a source-type rewrite.

The core dataflow is:

```text
SOURCE / SEMANTIC WORLD
────────────────────────────────────────

FieldId / DataComponentId
logical type T
constructor/read/write semantics
reflection
Eq / Hash
decomposition

                 │
                 ▼

ATTRIBUTE REPRESENTATION PLAN
────────────────────────────────────────

StorageRepresentation<T>
representation value
Physical = P
initialize witness
read witness
write witness

                 │
                 ▼

RUNTIME REPRESENTATION DESCRIPTOR
────────────────────────────────────────

RepresentationRuntimeId
exact T
exact P
materialized representation
materialized witnesses

                 │
       ┌─────────┴─────────┐
       ▼                   ▼

CLASS STORAGE          DATA STORAGE
────────────────       ─────────────────────

Value slot             ProductStorage words
slot→rep ID            ProductLayout derived
                       from exact physical P

       │                   │
       └─────────┬─────────┘
                 ▼

LOGICAL REPRESENTATION GATEWAY
────────────────────────────────────────

initialize(T) → P
read(StorageCell<P>) → T
write(StorageCell<P>, T) → Unit

                 │
                 ▼

RAW PHYSICAL AUTHORITY
────────────────────────────────────────

StorageCell<P>
activation-scoped
load/store P only
GC follows physical layout
```

The decisive implementation rule is:

> **The semantic world stays in T; the physical storage world is actually P; only the representation gateway crosses between them.**

That is the boundary P5 must make real.
