# P4 — `universe.typing`, shared type algebra, and runtime type values

| Field | Value |
|---|---|
| Plan | P4 |
| Phases | 4 (`universe.typing` facades and closed type algebra), 5 (runtime type values) |
| Depends on | P1 phase 1 and 2a; P2 phase 2b; canonical Universe typing-builtin identity; P2 const-native registry infrastructure only (full P2 phase 7 may complete later) |
| Unblocks | P5 membership kernel; completion of P2 phase 7 `const` agreement; complete `.type` semantics; runtime `is` over first-class type values |
| Normative authority | [`docs/spec/lang/typing/type-values.md`](../../../spec/lang/typing/type-values.md); [`docs/spec/lang/reflection/runtime-typing.md`](../../../spec/lang/reflection/runtime-typing.md); [`type.type-value`](../../../spec/lang/typing/type/type.type-value.md); [`type.identity`](../../../spec/lang/typing/type/type.identity.md); [`type.intersection`](../../../spec/lang/typing/type/type.intersection.md); [`type.normalization`](../../../spec/lang/typing/type/type.normalization.md); [Type-Level and Static Domains](../../../spec/lang/typing/type-level-domains.md); [Static Evaluation](../../../spec/lang/typing/static-evaluation.md); [Values](../../../spec/lang/objects/values.md) |
| Decisions | TDR-0095, TDR-0096, TDR-0097, TDR-0098, TDR-0100, TDR-0101, TDR-0103 |
| Draft input | [`type-values-runtime.md`](../type-values-runtime.md), reconciled with the normative authority and identity rules in [`Type Values`](../../../spec/lang/typing/type-values.md) (`RT-OBSERVATION-AUTHORITY`, `RT-IDENTITY-AUTHORITY-INDEPENDENT`) and the current P1/P2 plan interfaces |
| State | [`implementation-state.md`](../implementation-state.md) §2–§3 |
| Baseline audited | `main` at `34271d9db016436b3c311e56dee6b4d0f2866292` (`feat: implement type domains and typing builtins`); current workspace revision is recorded in [`implementation-state.md`](../implementation-state.md#8-working-environment) and must be checked before execution |

---

## 1. Objective

P4 establishes one canonical runtime model for Telos type values.

The plan has five inseparable outcomes:

1. **One closed type algebra.** Closed union/intersection normalization, semantic equivalence, closed subtyping, type-level application, stable fingerprints, and testability classification are implemented once below both `telos-semantic` and `telos-core`.
2. **One authority-independent runtime type identity.** A semantic type has the same runtime identity regardless of `TypingContext`, reflection capability, metadata pool, or whether it originated from compiled metadata or runtime construction.
3. **A three-tier runtime representation.** Non-generic nominal types reuse class objects; metadata-backed closed type forms use a compact immediate `ValueTag::TypeForm`; runtime-built forms use weakly hash-consed collectible heap overlays.
4. **The final `universe.typing` facade.** `TypeForm`, `AnyForm`, `Type`, `SubtypeOf`, `Testable`, `Meta`, `Any`, `Never`, `TypeShape`, and `Argument` remain the public proper-type/value ontology. `TypeTest<B>` is added as an orthogonal trait capability, with canonical conformance `Testable<B> |= TypeTest<B>`. The legacy marker-class descriptor taxonomy is retired.
5. **Universal runtime `.type` support.** Every observable Telos runtime value has a semantic runtime type. Generic and structural specialization is retained when required to make `.type`, membership, and reflection correct.

P4 is **not** a descriptor-object cleanup. Its architectural endpoint is:

```text
                    shared closed type algebra
                               │
                 ┌─────────────┴─────────────┐
                 │                           │
          compiler/static evaluator          VM
                 │                           │
             TypeStore                RuntimeTypeSystem
                                             │
                         ┌───────────────────┼───────────────────┐
                         │                   │                   │
                    class object       TypeForm immediate    overlay object
                         │                   │                   │
                         └───────────────────┼───────────────────┘
                                             │
                                  one type-value protocol
                                             │
                              authority-independent identity
                                             │
                                TypingContext projection
```

`TypingContext` becomes an authority-bearing reflection view over semantic metadata. It no longer owns semantic type identity or runtime type construction.

---

## 2. Scope

### 2.1 Owns

P4 owns implementation changes for:

- closed type algebra extraction and reuse;
- semantic intersection representation;
- deterministic canonical ordering of union/intersection members;
- closed type fingerprints and structural confirmation;
- runtime `CanonicalTypeId`;
- VM-wide base-type interning;
- `ValueTag::TypeForm`;
- runtime type-overlay representation and weak interning;
- GC tracing and stale-overlay pruning;
- generic-constructor/class-object separation at runtime;
- runtime heterogeneous type application;
- `Object.type`;
- exact runtime type evidence retained by specialization-bearing values;
- lazy materialization of type values;
- executable semantic-pool type constants and their caches;
- `LoadTypeConst` or the equivalent next-free bytecode;
- portable artifact encoding and validation for the above;
- final `universe.typing` facade;
- `TypeTest<B>` trait declaration and type-value-side conformance schema, without an existential trait-value representation;
- `TypeShape` and `Argument`;
- retirement of public marker descriptor classes;
- sealed type-value protocol selectors;
- runtime type equality/hash;
- type-value `kind`, `shape`, `display`, `|`, `&`, subtype/equivalence, `apply`, `constructor`, and the non-executing/testability-classification side of `testable`;
- authority-safe type observation and cache separation;
- static/runtime agreement for P4 type operations through P2's canonical const-native authorization layer.

### 2.2 Does not own

P4 does **not** own:

- inference variables or the open-world semantic solver;
- the full P5 membership-plan DAG;
- executable `Testable.admits` / `Testable.narrow`;
- lowering `is`, type patterns, or catch-handler matching to the P5 kernel;
- the P2 static evaluator's general call machinery;
- the P3 module-function implementation;
- redesign of the reflection capability vocabulary;
- cross-process persistence of VM-local runtime IDs;
- speculative whole-program erasure of observable generic type evidence.

P4 must expose the correct substrate for P5 without implementing a temporary competing membership path.

### 2.3 `TypeTest<B>` capability amendment

`Testable<B>` remains an intrinsic proper refinement type and retains the existing
`.testable -> Option<Testable<B>>` conversion. Add `TypeTest<B>` as a distinct trait
capability; do not remove `Testable`, place `TypeTest` in the proper-type lattice, or
represent the trait application as a runtime value. P4 owns the trait declaration and the
canonical `Testable<B> |= TypeTest<B>` conformance metadata. Trait operations such as
`admits` and `narrow` delegate to the same membership kernel; P4 supplies type identity and
conformance structure, while P5 owns executable membership plans.

---

## 3. Preconditions and dependency gates

P4 implementation must not silently build against transitional P1/P2 structures and then freeze them into runtime ABI.

### 3.1 P1 completion required

Before P4 runtime integration begins, verify that:

- `Type = TypeForm<Kind::Type>` is the canonical proper type classifier;
- canonical `Kind`, `Parameter`, `BinderMode`, and `BoundType` are established;
- classifier identity is by canonical declaration identity;
- `TypingBuiltins` consumes the canonical Universe declaration catalog;
- user homonyms never trigger builtin semantics;
- generic constructors carry their final kinds;
- pack/row classifier representation is stable;
- closed `Kind` values can round-trip through the P1 kind/value bridge.

P4 may prepare generic algebra infrastructure earlier, but it must not publish final Universe/runtime behavior against an incomplete P1 identity model.

### 3.2 P2 phase 2b completion required

Before P4 finalizes type application or runtime type metadata, verify that static values no longer live in `TypeStore`.

Target post-P2 shape:

```rust
pub enum StaticArgument {
    Type(TypeId),
    Value(StaticValueId),
    RecordRow(RecordRowId),
    Dynamic,
}

pub enum TypeData {
    // ...
    Exact(StaticValueId),
    // no ConstInt/StaticData/StaticDomainForm
}
```

P4 must not harden the current `RuntimeStaticArgument::Term(RuntimeTypeRef)` model into public runtime ABI.

### 3.3 Const-native registry infrastructure split

P4 needs exact-`CallableId` authorization for its `const native` type protocol, but full P2 phase 7 depends on P5.

Resolve the dependency by landing the following P2 infrastructure independently of full static-call closure:

```text
ConstNativeOperation
ConstNativeRegistry
canonical CallableId -> operation association
Universe source/registry bijection validation
static/runtime adapter registration
```

P4 then registers its operations. Full P2 phase 7 can complete after P5 adds the membership-backed operations.

### 3.4 Normative closure before ABI work

Before T5/T6 below alter runtime representation, close these specification questions:

1. `Object.type` is a universal observable operation.
2. `.type` means the most precise retained **runtime semantic type**, not automatically `exact(value)`.
3. exact singleton type `exact(v)` remains distinct from `v.type`.
4. direct `t.shape` uses public/caller-visible authority; privileged shape access is through explicit `TypingContext`, unless the specs deliberately choose another explicit authority source.
5. decide whether `display` is globally canonical/public or authority-filtered.
6. clarify the intended representation-observable behavior of `Unit` reification.
7. state the runtime type of a type value itself separately from the type value's denotation.

No implementation workaround may substitute for these semantic decisions.

---

## 4. Current state requiring replacement

Verified against the audited baseline:

### 4.1 Semantic graph

`telos-semantic/src/types/store.rs` currently has:

```rust
TypeData::Union(Box<[TypeId]>)
```

but no `Intersection`.

It also still carries transitional P2 static terms in the audited baseline.

### 4.2 Portable type graph

`telos-type-meta/src/type_node.rs` has `TypeNode::Union` but no intersection node.

### 4.3 Runtime handles

`telos-core/src/typing/handle.rs` defines:

```rust
pub enum RuntimeTypeRef {
    Base { pool: MetadataPoolId, node: TypeNodeId },
    Overlay(RuntimeOverlayTypeId),
}
```

`RuntimeOverlayTypeId` is not globally meaningful because the overlay itself currently belongs to a `TypingContext`.

### 4.4 Typing context

`telos-core/src/typing/context.rs` currently owns:

```rust
pub struct TypingContextData {
    pub base_pools: Box<[MetadataPoolId]>,
    pub profile: MetadataProfile,
    pub capabilities: TypingCapabilities,
    pub overlay: RuntimeTypingOverlay,
    pub descriptor_cache: HashMap<RuntimeSemanticHandle, ObjRef>,
}
```

This conflates:

```text
reflection authority
runtime type construction
runtime type identity
descriptor caching
```

P4 must split them.

### 4.5 Reification

`telos-core/src/typing/reify.rs::reify_type_form` currently:

1. returns a class object for any base `TypeNode::Nominal`;
2. otherwise probes the context-local descriptor cache;
3. allocates `TypingPayload::Descriptor { context, handle }`.

This is incompatible with the target model for:

- cross-context semantic identity;
- generic constructor values;
- compact metadata-backed type values;
- authority-independent equality/hash.

### 4.6 Runtime overlays

`telos-core/src/typing/overlay.rs` currently:

- lives under `TypingContext`;
- has `Union` but no `Intersection`;
- includes symbolic/open forms such as `SelfType`;
- uses context-local integer overlay IDs;
- accepts only the old static-argument representation.

P4 must replace this as the public runtime-type representation.

### 4.7 Value representation

`telos-core/src/value/repr.rs` currently uses tags `0..=13`. Tag 14 is free.

`Value` remains 16 bytes, so P4 can add a compact immediate type form without increasing `Value`.

### 4.8 Universe

`packages/universe/src/typing/types.telos` currently declares the type families but not the final protocol.

`packages/universe/src/reflection/typing/type-descriptor.telos` still publicly exposes:

```text
TypeDescriptor
AppliedType
UnionType
TupleType
RecordType
CallableType
TypeLambda
SpecialType
SelfType
```

These are transitional and must not remain the public type ontology.

### 4.9 Root object

`packages/universe/src/object/object.telos` has `class`, but no `type`.

P4 owns the runtime side of adding `.type` after the normative rule is closed.

---

## 5. Target runtime architecture

### 5.1 Runtime type system owner

Introduce a VM-wide owner conceptually equivalent to:

```rust
pub struct RuntimeTypeSystem {
    // Existing metadata authority may remain physically separate.
    base: TypeInternTable,
    overlays: OverlayInternTable,
}
```

It may be embedded into `RuntimeTypingRegistry` or owned beside it if that better fits current VM ownership. The architectural rule is mandatory:

> semantic runtime type identity is VM-wide and independent of `TypingContext`.

### 5.2 Three representations

| Form | Physical representation | Allocation |
|---|---|---|
| suitable non-generic nominal proper type | existing class object | none |
| closed metadata-backed type-level form | `ValueTag::TypeForm`, payload `CanonicalTypeId` | none after lazy interning |
| runtime-built closed form | heap overlay object, weakly hash-consed | one per distinct live canonical form |

A value's physical representation is not its semantic identity.

### 5.3 Canonical type entry

Preferred conceptual entry:

```rust
pub struct TypeInternEntry {
    pub source: CanonicalRuntimeTypeSource,
    pub fingerprint: Fingerprint128,
    pub kind: RuntimeKindRef,

    // Authority-neutral and optional/lazy:
    pub shape_skeleton: OnceCell<InternalTypeShape>,

    // P5 may later attach/cache certified membership data.
}
```

Do not store an authority-qualified public `TypeShape` here.

### 5.4 Base lookup

Maintain both:

```text
(pool, TypeNodeId) -> CanonicalTypeId
Fingerprint128 -> collision bucket of CanonicalTypeId
```

Base-pool integer identity is only a lookup accelerator.

When a new `(pool,node)` is encountered:

1. read its stable fingerprint;
2. probe the fingerprint bucket;
3. structurally confirm equality on fingerprint match;
4. reuse an existing canonical entry when equal;
5. otherwise allocate a new canonical entry;
6. memoize `(pool,node) -> canonical id`.

This permits the same type published by multiple metadata pools to share one runtime semantic identity.

### 5.5 VM-local IDs never serialize

Never serialize:

```text
CanonicalTypeId
RuntimeOverlayTypeId
MetadataPoolId
ClassId
ObjRef
```

as semantic type identity.

Artifacts persist stable structural/type metadata. Runtime IDs are rebuilt at load/materialization.

---

## 6. Shared closed type algebra

Create the shared algebra below both semantic checking and runtime execution.

Preferred owner:

```text
telos-type-meta::algebra
```

An equivalent lower crate is acceptable if dependency analysis shows a cleaner location.

### 6.1 Required dependency direction

```text
shared type algebra
    ↑              ↑
telos-semantic   telos-core
```

The shared layer must not depend on:

```text
telos-semantic inference/query DB
telos-core VM/Value/ObjRef
compiler source ranges
reflection TypingContext
```

### 6.2 Interface split

Prefer narrow traits:

```rust
pub trait TypeGraphView {
    type TypeId: Copy + Eq;
    type KindId: Copy + Eq;
    // read canonical node, kind, arguments, fingerprint ingredients...
}

pub trait TypeGraphBuild: TypeGraphView {
    // intern/build closed forms...
}

pub trait TypeHierarchyView {
    // canonical nominal ancestry/supertype information...
}
```

If heterogeneous static arguments require an additional static-value view, keep it separate rather than bloating `TypeGraphView`.

### 6.3 Shared operations

The shared layer must own closed:

```text
normalize_union
normalize_intersection
closed_equivalent
closed_subtype
closed_disjoint where required
kind_checked_apply
canonical_member_order
stable_fingerprint composition
testability classification
```

The exact API may differ; the ownership must not.

### 6.4 Solver boundary

Do **not** move `RelationOutcome` and the compiler's epistemic states into the lower algebra.

`telos-semantic` keeps:

```text
Blocked
DynamicBoundary
Cancelled
BudgetExceeded
InternalFailure
Uncertain
inference/open projections
```

When both operands are closed, the semantic solver delegates to the shared algebra.

### 6.5 Runtime boundary

The VM only receives validated closed forms, so it calls the same algebra without compiler inference state.

---

## 7. Intersection implementation

P4 owns semantic and runtime intersection. P5 depends on it for positive refinement.

### 7.1 Semantic node

Add post-P2:

```rust
TypeData::Intersection(Box<[TypeId]>)
```

### 7.2 Metadata node

Add:

```rust
TypeNode::Intersection(Box<[TypeNodeId]>)
```

### 7.3 Runtime overlay node

Add the equivalent closed runtime form.

### 7.4 Required behavior

Canonical intersection:

```text
flatten nested intersection
deduplicate
remove Any
Never absorbs
remove redundant supertypes
collapse zero/one-member cases according to algebra
deterministic member ordering
```

Canonical union:

```text
flatten nested union
deduplicate
remove Never
Any absorbs
remove subtype-redundant members
collapse one-member case
deterministic member ordering
```

### 7.5 Canonical order

Never sort canonical members by:

```text
TypeId
TypeNodeId
CanonicalTypeId
MetadataPoolId
RuntimeOverlayTypeId
ClassId
ObjRef
```

Use:

```text
Fingerprint128
+
stable structural tie-break on fingerprint collision
```

This order must be deterministic across processes and independent of interning order.

### 7.6 Files to audit/update

At minimum:

```text
telos-semantic/src/types/store.rs
telos-semantic/src/types/relation.rs
telos-semantic/src/types/artifact.rs
telos-semantic type formatter/presentation paths
telos-type-meta/src/type_node.rs
telos-type-meta fingerprint/budget decode paths
telos-compiler-artifact semantic type codecs
telos-core artifact semantic loader/validator
telos-core typing inspection
tests and schema fixtures
```

---

## 8. `ValueTag::TypeForm`

### 8.1 Add immediate tag

Use the next free tag at landing time; in the audited baseline this is:

```rust
TypeForm = 14
```

Add explicit encode/decode support and tests.

### 8.2 Payload

Prefer a compact VM-local ID:

```rust
#[repr(transparent)]
pub struct CanonicalTypeId(pub u32);
```

unless actual measured limits justify a larger ID.

The `Value` payload remains `u64`; unused bits remain reserved.

### 8.3 Value ABI gate

Add/retain a compile-time or unit assertion:

```rust
size_of::<Value>() == 16
```

The new tag must not grow `Value`.

### 8.4 Accessors

Add internal constructors/accessors equivalent to:

```rust
Value::type_form(CanonicalTypeId)
Value::as_type_form() -> Option<CanonicalTypeId>
```

Do not expose raw runtime IDs to Telos.

---

## 9. Nominal and class-object bridge

### 9.1 Preserve non-generic nominal identity

For a suitable non-generic nominal proper type:

```text
reify(Int) === Int
```

must remain true.

### 9.2 Do not treat every `Nominal` node as a class object

The existing `reify_type_form` fast path is too broad.

For a generic class `G`, distinguish:

```text
G                  class object in value position
instances(G)       proper type denoted by that class object
G.constructor      type-level constructor value
```

The constructor has arrow kind and is not the class object.

### 9.3 Canonical decision

Use canonical declaration + kind/generic metadata to decide whether a form maps to:

```text
class object
TypeForm immediate
overlay
```

Never decide by declaration name.

### 9.4 `Meta.constructor`

Implement:

```text
non-generic class object -> same class object
generic class object     -> canonical constructor type-form value
```

### 9.5 Required tests

```text
reify_non_generic_nominal_returns_class_object
generic_class_object_is_not_constructor
generic_constructor_kind_is_arrow
meta_constructor_non_generic_returns_self
meta_constructor_generic_returns_constructor
constructor_identity_stable_across_contexts
```

---

## 10. Runtime overlay redesign

### 10.1 Remove overlay ownership from `TypingContextData`

Delete or migrate:

```rust
TypingContextData::overlay
```

from semantic type identity.

`TypingContextData` should retain:

```text
metadata snapshot/pools or equivalent view
profile
capabilities
authority-sensitive descriptor caches where still appropriate
```

### 10.2 Preserve context-bound reflection descriptors separately

`TypingPayload::Descriptor { context, handle }` may remain for reflection entities such as:

```text
GenericSignature
GenericConstraint
CallableSignature
CallableParameter
FieldSignature
TypeUse
```

Those are observations and may legitimately be context-bound.

Do not use that payload as a runtime type value.

### 10.3 Overlay object

Use a dedicated object/payload for runtime-built closed type values, conceptually:

```rust
pub struct RuntimeTypeOverlayObject {
    pub class: ClassId, // internal TypeDescriptor facade class
    pub fingerprint: Fingerprint128,
    pub kind: RuntimeKindRef,
    pub node: RuntimeClosedTypeNode,
}
```

The exact location/boxing may follow current heap-size conventions.

### 10.4 Closed node set

Runtime public type overlays must not include unresolved:

```text
Parameter
Self
AssociatedProjection
TypeMemberProjection
inference variable
```

Remove or separate the current `RuntimeOverlayTypeNode::SelfType` from public runtime type values.

Reflection may continue to inspect symbolic metadata through a different path.

### 10.5 Weak interner

Maintain:

```text
Fingerprint128 -> SmallVec/Vec<ObjRef>
```

where entries are weak in the semantic sense: the interner is not a GC root.

On lookup:

1. discard dead entries;
2. structurally compare live candidates with matching fingerprint;
3. reuse exact canonical overlay;
4. otherwise allocate and append.

### 10.6 GC pruning

After collection, prune dead overlay interner entries using `Heap::try_get` or the appropriate non-panicking liveness check.

### 10.7 GC tracing

A live overlay must trace every heap-backed child needed for semantic identity:

```text
overlay type children
static-value arguments if heap-backed
record-row contained evidence
other retained type-value objects
```

A live parent overlay may not retain dangling child type references.

### 10.8 DoS bounds

Preserve bounded construction:

```text
max type depth
max union/intersection fanout
max product members
max generic arguments
max construction work
```

Use the repository's existing budget conventions where possible.

---

## 11. Runtime heterogeneous type application

Post-P2, runtime type application must support generic parameters classified by more than `Type`.

### 11.1 Runtime argument model

Replace the old semantic assumption:

```rust
RuntimeStaticArgument::Term(RuntimeTypeRef)
```

with a representation equivalent to:

```rust
pub enum RuntimeTypeArgument {
    Type(RuntimeTypeValueRef),
    StaticValue(RuntimeStaticValueRef),
    RecordRow(RuntimeRecordRow),
    Dynamic,
}
```

Names are implementation-level.

### 11.2 Classifier-directed validation

For:

```telos
F.apply(*arguments)
```

the runtime:

1. reads the closed arrow kind;
2. groups arguments according to `BinderMode`;
3. validates each argument against its classifier;
4. performs bound-level substitution;
5. constructs the resulting closed form;
6. normalizes/interns it;
7. returns the canonical runtime type value.

### 11.3 Static-value identity

Runtime generic static-value arguments must enter type identity using Telos semantic exactness/canonical static identity.

Do **not** use:

```text
user ==
user hash
ObjRef
memory address
allocation order
```

P2 must expose enough canonical/static-value identity information for P4 fingerprints.

### 11.4 Dynamic

`Boundary::Dynamic` remains a boundary argument, not a type value.

It may appear as a generic argument only where the normative type-level rules admit it.

### 11.5 Runtime closedness

If an application would produce an unresolved symbolic result, it must fail before public reification. Public runtime type values are closed.

---

## 12. Universal `.type`

P4 must implement the project decision that every observable Telos value has a runtime semantic type.

### 12.1 Universe surface

After normative closure, add an operation equivalent to:

```telos
native primitive type -> Type
```

to the foundational object protocol.

Its exact static return may need refinement if some objects can return more precise `TypeForm` classifiers; default surface behavior should remain coherent with the normative object model.

### 12.2 Semantic meaning

`value.type` returns:

> the most precise runtime semantic type represented for that value.

It is not automatically:

```text
exact(value)
```

### 12.3 Central runtime authority

Implement one central function, e.g.:

```rust
RuntimeTypeSystem::type_of(value, vm)
```

or an equivalent `VM` method.

Do not scatter `.type` semantics across unrelated primitives.

### 12.4 Category matrix

The implementation must explicitly cover at least:

| Value | `.type` source |
|---|---|
| Int/Float/Bool/Char/Symbol/etc. | canonical primitive nominal type |
| ordinary non-generic instance | class object |
| generic class instance | retained specialization evidence |
| data instance | runtime data descriptor exact type or nominal fallback |
| enum/case | exact normative enum/case evidence |
| Tuple/Record/Pack | anonymous product/runtime structural descriptor |
| class object | metatype/class-object rule |
| module/package | runtime behavior class/type rule |
| closure/method/family | canonical callable/runtime class rule as specified |
| runtime type value | classifier of the type value, not its denotation |

### 12.5 Denotation/classifier/type distinction

Maintain these as distinct:

```text
type value t
    denotes: semantic type/type-level form represented by t

classifier(t)
    TypeForm<t.kind>

t.type
    runtime semantic type of the runtime value t
```

Do not collapse them.

---

## 13. Exact runtime type evidence

Universal `.type` makes specialization evidence observable.

### 13.1 Rule

If `value.class` does not determine `value.type`, runtime state must retain enough exact type evidence to recover the specialization.

### 13.2 Non-generic fast path

For a non-generic nominal instance:

```text
no extra exact-type payload required
.type -> class object
```

### 13.3 Generic instances

Generic specializations need compact evidence:

```text
Box<Int>
Box<String>
```

may share class behavior but must return different `.type` values when the specialization is semantically retained.

### 13.4 Preferred representation

Avoid attaching a descriptor object to every instance.

Prefer a compact token/handle, conceptually:

```rust
enum RuntimeExactTypeEvidence {
    ClassSufficient,
    Canonical(CanonicalTypeId),
    Overlay(ObjRef), // or another traced compact reference
}
```

The exact packing may be optimized.

Target incremental instance cost should be 4–8 bytes where extra evidence is required; measure before finalizing.

### 13.5 Existing evidence integration

Reuse or align with:

```text
RuntimeDataDescriptor.exact_type
anonymous product descriptor exact_type
```

so data objects, products, and ordinary instances share one semantic concept rather than parallel type-evidence systems.

### 13.6 Erasure

P4 must not erase observable specialization merely because dispatch uses only the class.

Whole-program erasure is legal only if an optimizer proves that removing the evidence cannot affect:

```text
.type
membership
reflection
type equality/hash
other specified type observation
```

The initial P4 implementation should retain evidence conservatively.

### 13.7 P5 interaction

Missing specialization evidence must not later mean "membership false."

If evidence is required to test an applied generic form and is unavailable, that form is not runtime-testable through that representation. P5 owns the final membership rule.

---

## 14. `Kind` runtime values

### 14.1 Remove runtime kind descriptor ontology

Current `reify_kind_form` materializes class/descriptor objects.

P4 must instead return intrinsic `Kind` data values.

### 14.2 Reuse P1 bridge

Consume the canonical conversion:

```text
kind_to_value
value_to_kind
```

or its final implementation equivalent.

Do not create a second VM-only kind universe.

### 14.3 `.kind`

`TypeForm<K>.kind` returns a `Kind` data value.

### 14.4 No reflection authority required

A type form's kind is semantic identity data, not private structural reflection.

It may be cached globally.

---

## 15. Universe facade migration

### 15.1 Final `universe.typing` layout

Target modules:

```text
universe.typing.domain
    Kind
    Parameter
    BinderMode
    BoundType

universe.typing.type
    TypeForm
    AnyForm
    Type
    SubtypeOf
    Testable
    Meta
    Any
    Never
    type-value protocol

universe.typing.boundary
    Boundary

universe.typing.shape
    TypeShape
    Argument
```

Exact filenames may follow current package conventions (`types.telos` vs `type.telos`) but public module ownership must match the normative specification.

### 15.2 Add `TypeShape`

Implement the normative intrinsic data cases:

```telos
intrinsic data TypeShape {
    Top
    Bottom
    Nominal(_ declaration: DeclarationRef)
    Applied(_ origin: AnyForm, _ arguments: PositionalPack<Argument>)
    Union(_ members: PositionalPack<Type>)
    Intersection(_ members: PositionalPack<Type>)
    Exact(_ value: Any)
    Product(_ shape: ProductShape)
    Callable(_ signature: CallableShape)
}

intrinsic data Argument {
    Static(_ value: Any)
    Dynamic
}
```

Use current canonical product/callable reflection types instead of inventing duplicates.

### 15.3 Retire public marker descriptors

Remove or internalize:

```text
AppliedType
UnionType
TupleType
RecordType
CallableType
TypeLambda
SpecialType
SelfType
```

`TypeDescriptor` may remain private/internal as the runtime class of overlay objects if useful.

### 15.4 Prelude

Ensure final prelude exports remain canonical:

```text
Type
Kind
Any
Never
Dynamic
SubtypeOf
Testable
Meta
```

using the shared Universe declaration catalog.

---

## 16. Sealed type-value protocol

### 16.1 Universe declarations

Implement the final protocol approximately as:

```telos
impl<K: Kind> TypeForm<K> {
    const native kind -> Kind
    const native shape -> TypeShape
    const native display -> String
    const native ==(_ other: AnyForm) -> Bool
    const native hash -> Int
}

impl Type {
    const native isSubtype(of _ other: Type) -> Bool
    const native isEquivalent(to _ other: Type) -> Bool
    const native |(_ other: Type) -> Type
    const native &(_ other: Type) -> Type
}

impl<B: Type> SubtypeOf<B> {
    const native testable -> Option<Testable<B>>
}

impl<B: Type> Testable<B> {
    const native admits(_ value: Any) -> Bool
    const native narrow(_ value: Any) -> Option<B>
}

impl<C: Type> Meta<C> {
    const native constructor -> AnyForm
}
```

P5 owns executable `admits`/`narrow`, but their declarations can exist when the facade lands.

### 16.2 Sealed selectors

Reject class-side declarations that shadow the semantic protocol.

Audit at least:

```text
kind
shape
display
apply
constructor
testable
admits
narrow
isSubtype
isEquivalent
|
&
==
hash
```

Use `declaration.sealed-type-protocol` or the final diagnostic ID.

### 16.3 Exact callable identity

Native registration is keyed by canonical `CallableId`.

Never select these operations by:

```text
selector spelling alone
owner display name
module path/name reconstruction
```

### 16.4 Native versus intrinsic

The protocol methods execute at runtime and remain `native`, not `intrinsic`.

Their `const` modifier authorizes the same semantic operation during static evaluation.

---

## 17. Const-native operation integration

### 17.1 Registry rows

P4 should add exact registry operations for at least:

```text
TypeKind
TypeShape
TypeDisplay
TypeEq
TypeHash
TypeIsSubtype
TypeIsEquivalent
TypeUnion
TypeIntersection
TypeApply
TypeConstructor
TypeTestableClassify
```

Names may follow P2's final enum conventions.

### 17.2 Shared implementation substrate

These operations delegate to the shared type algebra/runtime type system.

They do not go through the primitive arithmetic/string `telos-const-kernel`.

### 17.3 P5 rows

Reserve/declare but do not implement through a temporary path:

```text
Admits
Narrow
```

P5 supplies the one membership kernel.

### 17.4 Agreement

For every completed P4 `const native` operation:

```text
static evaluation result
==
runtime result
```

for closed inputs, including canonical normalization and hashing.

---

## 18. Type equality and hashing

### 18.1 Equality

Implement representation-independent semantic identity:

```text
same canonical representation
    -> true

else fingerprint differs
    -> false

else
    -> structural semantic confirmation
```

A fingerprint collision must never imply equality by itself.

### 18.2 Cross-representation equality

Required:

```text
metadata-backed List<Int>
==
runtime-built List.constructor.apply(Int)
```

when they denote the same type.

### 18.3 Nominal bridge

Class object identity can serve as the fast path for suitable nominal type values.

### 18.4 Hash

Use a stable derivation of the canonical `Fingerprint128`.

Never hash VM-local IDs.

### 18.5 Cross-run rule

The same semantic type under the same artifact set must produce the same type-value hash across runs.

---

## 19. Authority-safe observation

### 19.1 Identity is authority-neutral

Reflection capability must never affect:

```text
type equality
type hash
normalization
subtyping
equivalence
membership semantics
kind
```

### 19.2 Observation is authority-sensitive

Potentially capability-sensitive results include:

```text
TypeShape
private declaration details
signatures
source uses
proof information
implementation provenance
```

### 19.3 Internal skeleton

Preferred architecture:

```text
canonical type
    ↓
InternalTypeShape
    +
current authority
    ↓
public TypeShape
```

`InternalTypeShape` is trusted internal data and may contain private semantic structure.

### 19.4 Cache rule

A cache may be:

- authority-neutral; or
- keyed by every authority-relevant input.

It may not reuse a privileged public observation under weaker authority.

### 19.5 Critical sequence tests

Both must pass:

```text
privileged shape
then public shape
    -> public remains redacted
```

and:

```text
public shape
then privileged shape
    -> privileged may reveal more
```

Identity/hash must remain unchanged in both sequences.

### 19.6 `Testable`

Possessing `Testable<B>` permits executing its membership evidence after P5, but does not grant private reflection authority over the type's internal shape.

---

## 20. `display`

Before implementation, classify `display` as one of:

### Preferred

```text
canonical public semantic display
```

which never exposes private source spelling or inaccessible aliases and may be globally cached.

### Alternative

authority-filtered display
```

which must use the same projection discipline as `shape`.

Record the choice in the normative/implementation documentation. Do not let current formatting helpers decide accidentally.

---

## 21. Lazy materialization and type constants

### 21.1 Use immutable recipe + side cache

Do not patch semantic constant recipes in place.

Follow the existing `ExecutableSemanticPool` pattern:

```rust
pub struct ExecutableSemanticPool {
    // ...
    pub type_constant_specs: Vec<RuntimeTypeConstantSpec>,
    pub type_constant_caches: Vec<Cell<Option<Value>>>,
}
```

Exact synchronization primitive may differ if `Value`/VM ownership requires it.

### 21.2 Type constant spec

A spec should identify a validated stable/base type recipe, not a VM-local `CanonicalTypeId`.

For example:

```text
pool-local validated type-node reference
or
portable artifact structural type reference
```

according to current executable-pool architecture.

### 21.3 `LoadTypeConst`

Add the next free bytecode at landing time.

Do not hardcode the audited next opcode number in the plan.

Semantics:

```text
LoadTypeConst k
    if cache[k] populated:
        push cached Value
    else:
        materialize validated type spec through RuntimeTypeSystem
        cache
        push
```

### 21.4 Use-site laziness

Emit type materialization only when a type-level expression escapes as a value.

No `LoadTypeConst` for:

```text
annotation-only type
static semantic checking
static P5 membership plan target
receiver use that can compile directly to class/origin behavior
```

### 21.5 Allocation requirement

Metadata-backed type values allocate no heap object after canonicalization unless their normative representation is an overlay for a genuinely runtime-built form.

---

## 22. Artifact and schema work

### 22.1 Durable changes

Audit/update:

```text
telos-type-meta type graph
semantic metadata bundle
semantic-world artifact
portable executable semantic pool
portable instruction manifest
core artifact conversion
core artifact validator
Universe artifact
```

### 22.2 Schema versioning

Use the **next free schema/version number at landing time**.

Do not mutate the meaning of an existing version.

### 22.3 New durable concepts

P4 may require artifact representation for:

```text
Intersection
post-P2 heterogeneous StaticArgument
type constant specs
LoadTypeConst
additional exact-type/runtime type recipes where required
```

### 22.4 Validation

Before source-free execution, validate:

```text
type-node indices
kind-node indices
closedness
no Self
no unresolved parameter
no unresolved projection
applied argument arity
argument classifier compatibility
union/intersection member validity
depth/fanout bounds
static-value argument references
type constant indices
```

The runtime should consume validated closed recipes rather than re-run compiler well-formedness checks on every load.

---

## 23. `TypingContext` refactor

### 23.1 After P4

`TypingContextData` should conceptually contain:

```text
metadata snapshot/view
profile
capabilities
authority-sensitive reflection cache(s)
runtime-world / snapshot information
```

It should not own:

```text
canonical type identity
runtime type overlays
type normalization
type equality/hash
```

### 23.2 `typing/inspect.rs`

Refactor current context-coupled type inspection into:

```text
authority-neutral semantic type access
+
authority-sensitive reflection projection
```

Possible module split:

```text
telos-core/src/typing/type_system.rs
telos-core/src/typing/type_view.rs
telos-core/src/typing/shape.rs
telos-core/src/typing/reflect.rs
```

Exact names are non-normative.

### 23.3 Existing descriptor cache

Keep context-local weak caching only for descriptors whose public observation is context-specific.

A type value itself must not become context-specific merely because it is observed through a reflection context.

---

## 24. Special forms

### 24.1 No stringly semantic specials

Retire semantic use of:

```rust
RuntimeOverlayTypeNode::Special(Box<str>)
```

for canonical types.

Use explicit semantic nodes.

### 24.2 `Any`

Canonical intrinsic proper type.

`testable` classification succeeds; P5 membership plan is constant true.

### 24.3 `Never`

Canonical intrinsic proper type.

`testable` classification succeeds; P5 membership plan is constant false.

### 24.4 `Unit`

Resolve the representation rule before implementation and test its required exactness/identity behavior.

### 24.5 `Dynamic`

`Boundary::Dynamic` is not a type value.

It must never be accepted as a runtime right-side type value and never inhabit `AnyForm`.

---

## 25. Testability boundary

P4 determines whether a closed type form has complete runtime evidence in principle.

P5 builds/executes the certified plan.

### 25.1 P4 responsibilities

P4 should provide a classification API with results equivalent to:

```text
Testable
NotTestable(reason)
RequiresP5Plan
```

Exact enum shape is implementation-level.

### 25.2 No wrapper

Successful:

```telos
t.testable
```

returns the same semantic type value refined as `Testable<B>`:

```text
Some(t)
```

No `TestableDescriptor` allocation.

### 25.3 Generic applications

Testability of an applied generic depends on whether the runtime value representation retains the specialization evidence required by the eventual P5 plan.

P4 must expose that evidence model; P5 owns the final membership semantics.

---

## 26. Task decomposition

## T1 — Normative and dependency closure

**Goal:** remove semantic ambiguities before runtime ABI changes.

### Work

1. Confirm the authority-neutral identity and per-observation filtering rules in `Type Values` §§6–8; align any cache or projection work with `RT-OBSERVATION-AUTHORITY` and `RT-IDENTITY-AUTHORITY-INDEPENDENT`.
2. Close `Object.type` semantics.
3. Distinguish `.type` from `exact(v)`.
4. Define `.type` of type values versus denotation/classifier.
5. Resolve direct `shape` authority source.
6. Resolve `display` authority policy.
7. Resolve `Unit` reification representation.
8. Split P2 const-native registry infrastructure from full P2 phase 7 if not already done.
9. Update `implementation-state.md` dependencies and gaps.

### Gate P4-G1

No unresolved semantic question above remains.

---

## T2 — Shared closed algebra substrate

**Goal:** establish a lower semantic owner before runtime representation work.

### Work

1. Introduce `TypeGraphView` / `TypeGraphBuild` or equivalent.
2. Introduce hierarchy/static-value view interfaces only where required.
3. Move/implement closed canonical member ordering.
4. Implement closed union normalization.
5. Implement closed intersection normalization.
6. Implement closed semantic equality/equivalence.
7. Implement closed subtype.
8. Implement kind-checked closed application.
9. Implement stable fingerprint helpers.
10. Add focused pure-algebra tests.

### Gate P4-G2

Semantic `TypeStore` closed operations can delegate to the shared algebra without regression.

---

## T3 — Intersection through semantic and metadata layers

**Goal:** make intersection a first-class persistent type form.

### Work

1. Add `TypeData::Intersection`.
2. Add `TypeNode::Intersection`.
3. Update type formatting/presentation.
4. Update structural hashing/fingerprints.
5. Update metadata encode/decode/budget validation.
6. Update semantic graph artifact codecs.
7. Update semantic relation handling.
8. Update relocation/import paths.
9. Bump schema(s) at landing time.
10. Add round-trip and corruption tests.

### Gate P4-G3

Intersection survives source -> semantic graph -> metadata/artifact -> reload with canonical identity preserved.

---

## T4 — Universe facade and protocol identities

**Goal:** land the public ontology before VM protocol dispatch.

### Work

1. Add `TypeShape`.
2. Add `Argument`.
3. Preserve `TypeForm`/`Type`/`SubtypeOf`/`Testable`/`Meta` protocol declarations and add
   the `TypeTest<B>` trait with canonical `Testable<B> |= TypeTest<B>` conformance.
4. Add canonical Universe catalog rows/keys as needed.
5. Retire public marker descriptor classes.
6. Retire old kind descriptor facade.
7. Add sealed-selector checks.
8. Add diagnostic coverage.
9. Verify prelude identity.
10. Register P4 const-native operations by exact `CallableId`.

### Gate P4-G4

Universe builds with one canonical public type-value ontology and no spelling-based type-protocol ownership.

---

## T5 — VM base type interning and `ValueTag::TypeForm`

**Goal:** provide allocation-free metadata-backed runtime type values.

### Work

1. Add `CanonicalTypeId`.
2. Add VM-wide type interner.
3. Add `(pool,node)` memo.
4. Add fingerprint collision buckets.
5. Add structural confirmation.
6. Add `ValueTag::TypeForm`.
7. Add `Value` constructors/accessors.
8. Keep `Value` at 16 bytes.
9. Rework `reify_type_form`.
10. Implement non-generic nominal class-object bridge.
11. Implement generic constructor distinction.
12. Implement `Meta.constructor`.
13. Add cross-pool canonicalization tests.

### Gate P4-G5

The same metadata-backed semantic type has one runtime semantic identity regardless of pool or reflection context.

---

## T6 — Runtime overlay ownership, interning, and GC

**Goal:** make runtime-built closed type forms canonical and collectible.

### Work

1. Remove semantic overlay ownership from `TypingContextData`.
2. Add runtime type overlay object/payload.
3. Add explicit closed runtime node forms.
4. Add `Intersection`.
5. Remove symbolic/open public runtime forms.
6. Add weak fingerprint interner.
7. Add structural confirmation.
8. Add tracing of overlay children.
9. Add GC stale-entry pruning.
10. Add construction budgets.
11. Refactor `typing/inspect.rs` to consume VM-wide type views.

### Gate P4-G6

Runtime-generated type values can be reclaimed; the interner does not leak them; equal live overlays are reused.

---

## T7 — Runtime heterogeneous application

**Goal:** make arrow-kinded runtime type forms fully match the post-P2 classifier model.

### Work

1. Replace old runtime static-argument model.
2. Support type-level-form arguments.
3. Support static-value arguments.
4. Support record-row arguments.
5. Support `Dynamic` argument where legal.
6. Validate `BinderMode` collection.
7. Validate classifier membership.
8. Perform bound-level substitution.
9. Normalize result through shared algebra.
10. Canonicalize to class/immediate/overlay.
11. Add heterogeneous generic tests.

### Gate P4-G7

Runtime `apply` and static application agree on all closed admitted inputs.

---

## T8 — Exact runtime type evidence and `.type`

**Goal:** make runtime type observation correct for every value category.

### Work

1. Add `Object.type` Universe declaration/native identity.
2. Add central runtime `type_of`.
3. Define evidence carrier for generic class instances.
4. Integrate data descriptors.
5. Integrate anonymous product descriptors.
6. Integrate enum/case representation.
7. Integrate class objects/metatypes.
8. Integrate type values themselves.
9. Audit modules/packages/callables and other native value categories.
10. Ensure non-generic nominal `.type` is allocation-free.
11. Ensure generic `.type` is O(1) after canonicalization.
12. Add erasure-safety assertions/tests where appropriate.

### Gate P4-G8

Every observable surface value returns the normative runtime semantic type and no `.type` path reconstructs erased generic arguments from class identity.

---

## T9 — Lazy type constants and bytecode

**Goal:** materialize type values only when they escape.

### Work

1. Add immutable type constant specs to `ExecutableSemanticPool`.
2. Add side caches.
3. Add next-free `LoadTypeConst` bytecode.
4. Add compiler lowering.
5. Add portable instruction representation.
6. Add core artifact conversion.
7. Add validator cases.
8. Add source-free execution tests.
9. Add use-site elision tests.
10. Add cache-hit allocation tests.

### Gate P4-G9

A compile-time type used only semantically allocates nothing; a type value that escapes materializes lazily and becomes an O(1) cached load.

---

## T10 — Authority-safe `shape` and reflection refactor

**Goal:** separate semantic type identity from public observation authority.

### Work

1. Add `InternalTypeShape`.
2. Add one-level authority-neutral shape skeleton construction.
3. Add public projection through current authority.
4. Prevent privileged public result reuse under weaker authority.
5. Refactor direct `shape`.
6. Refactor explicit `TypingContext` shape/metadata queries.
7. Apply the final `display` authority rule.
8. Preserve context-local caches only where observation-specific.
9. Add strong->weak and weak->strong cache-order tests.

### Gate P4-G10

Cache population order cannot leak private structural information.

---

## T11 — Protocol natives and static/runtime agreement

**Goal:** route the final type-value protocol to the shared algebra/runtime type system.

### Work

Implement and register:

```text
kind
shape
display
==
hash
isSubtype
isEquivalent
|
&
apply
constructor
testable classification
```

For each:

1. runtime native adapter;
2. static-evaluator adapter through `ConstNativeRegistry`;
3. canonical callable identity validation;
4. agreement tests;
5. no duplicate semantic implementation.

Do not implement `admits`/`narrow` with a temporary alternate membership relation.

### Gate P4-G11

For closed inputs, runtime and static `const native` type operations agree exactly.

---

## T12 — Artifact, GC, performance, and release closure

**Goal:** prove the architecture is durable and non-regressive.

### Work

1. Run artifact round-trip/corruption tests.
2. Run cross-pool identity tests.
3. Run GC overlay collection tests.
4. Run authority leak tests.
5. Run exact-type evidence tests.
6. Benchmark `.type`.
7. Benchmark repeated type constants.
8. Benchmark union/intersection reconstruction.
9. Benchmark repeated/alternating `shape`.
10. Check VM dispatch/value ABI.
11. Update `implementation-state.md`.
12. Remove obsolete descriptor/overlay compatibility code that is no longer referenced.

### Gate P4-G12

All release invariants in §30 hold and P5 can be implemented without introducing a second runtime type identity system.

---

## 27. File-level implementation map

This is an implementation guide, not an exhaustive list. Re-audit `main` before patching.

### `telos-type-meta`

Likely areas:

```text
src/type_node.rs
src/kind.rs
src/fingerprint.rs or equivalent fingerprint owner
src/bundle.rs
src/header.rs
budget decode/validation derives
```

Own:

- intersection node;
- stable graph representation;
- shared lower algebra if located here;
- fingerprints;
- schema bump.

### `telos-semantic`

Likely areas:

```text
src/types/store.rs
src/types/relation.rs
src/types/artifact.rs
src/types/kind_value.rs
src/typing_builtins.rs
src/static_value/*
src/const_native/*
src/api_surface/*
```

Own:

- `TypeData::Intersection`;
- shared algebra adapters;
- semantic solver delegation;
- exact canonical Universe identities;
- P4 const-native authorization;
- post-P2 static-value integration.

### `telos-core`

Likely areas:

```text
src/typing/handle.rs
src/typing/reify.rs
src/typing/registry.rs
src/typing/context.rs
src/typing/overlay.rs
src/typing/inspect.rs
src/heap/typing.rs
src/heap/object.rs
src/value/repr.rs
src/value/mod.rs
src/chunk.rs
src/vm/*
src/modules/semantic_lowering.rs
src/modules/materialize.rs
src/artifact/semantic.rs
src/artifact/instruction.rs
src/artifact/validate.rs
src/primitive/typing.rs
src/universe/*
```

Own:

- VM runtime type system;
- immediate tag;
- overlays;
- GC;
- `.type`;
- exact evidence;
- type constants;
- protocol runtime adapters.

### `telos-compiler-artifact`

Likely areas:

```text
semantic type-store codec
executable instruction manifest/codec
executable semantic-pool codec
schema/version constants
```

### `telos-native-meta`

Own canonical Universe native/intrinsic association rows for the type-value protocol.

### Universe

At minimum audit:

```text
packages/universe/src/typing/.telos
packages/universe/src/typing/domain.telos
packages/universe/src/typing/types.telos
packages/universe/src/typing/boundary.telos
packages/universe/src/typing/shape.telos        # new/final
packages/universe/src/object/object.telos
packages/universe/src/reflection/typing/*
```

---

## 28. Required tests

### 28.1 Algebra

```text
union_flattens
union_deduplicates
union_eliminates_never
union_collapses_any
union_removes_subtype_redundancy
intersection_flattens
intersection_deduplicates
intersection_eliminates_any
intersection_collapses_never
intersection_removes_supertype_redundancy
normalization_is_idempotent
normalization_order_is_process_id_independent
static_and_runtime_normalization_agree
closed_subtype_agrees_across_semantic_and_runtime_graphs
```

### 28.2 Runtime identity

```text
base_type_reifies_stably
same_type_from_two_metadata_pools_shares_semantic_identity
base_type_equals_equivalent_runtime_overlay
type_identity_independent_of_typing_context
type_hash_independent_of_typing_context
fingerprint_collision_requires_structural_confirmation
```

### 28.3 Nominal/generic bridge

```text
reify_int_is_int_class_object
generic_class_object_is_distinct_from_constructor
generic_constructor_kind_is_arrow
meta_constructor_non_generic_identity
meta_constructor_generic_identity
```

### 28.4 `.type`

```text
int_type
float_type
bool_type
non_generic_instance_type
generic_instance_type_preserves_specialization
data_instance_type
variant_type
tuple_type
record_type
class_object_type
module_type
closure_type
type_value_runtime_type
```

### 28.5 Runtime application

```text
type_constructor_apply_type_argument
type_constructor_apply_static_value_argument
type_constructor_apply_record_row
type_constructor_apply_dynamic_where_admitted
runtime_apply_kind_error
runtime_apply_arity_error
runtime_apply_matches_static_application
```

### 28.6 Authority

```text
same_type_shared_across_contexts
privileged_shape_does_not_leak_to_public_context
public_then_privileged_shape_can_reveal_more
type_hash_same_across_authorities
type_equality_same_across_authorities
testable_does_not_grant_private_shape
restrict_to_attenuates_observation
```

### 28.7 GC

```text
overlay_type_collects
overlay_interner_not_root
dead_overlay_entries_pruned
live_parent_overlay_keeps_child_evidence_alive
recreating_collected_overlay_preserves_semantic_equality
```

### 28.8 Type constants

```text
type_constant_materializes_once
type_constant_cache_hit_allocates_nothing
annotation_does_not_emit_load_type_const
direct_receiver_type_form_does_not_materialize
escaping_type_value_emits_load_type_const
portable_type_constant_round_trip
source_free_type_constant_execution
```

### 28.9 Artifact validator

Reject:

```text
out_of_bounds_type_constant
unresolved_runtime_parameter
runtime_self_type
runtime_unresolved_projection
bad_applied_arity
bad_applied_classifier
bad_intersection_member
excessive_type_depth
excessive_union_intersection_fanout
invalid_static_value_argument
```

### 28.10 Sealed protocol

At least one test per selector family plus a table-driven full set.

---

## 29. Performance and memory gates

P4 must not make type reflection a tax on ordinary execution.

### P4-PERF-1 — Value ABI

```text
size_of::<Value>() == 16
```

### P4-PERF-2 — Non-generic `.type`

```text
O(1)
zero allocation
```

### P4-PERF-3 — Generic `.type`

After canonicalization:

```text
O(1) evidence access
zero allocation
```

### P4-PERF-4 — Base type constant

After first load:

```text
O(1)
zero allocation
```

### P4-PERF-5 — Same-representation equality

```text
O(1)
```

### P4-PERF-6 — Runtime overlay reuse

Repeated construction of the same live normalized overlay performs no new live overlay allocation.

### P4-PERF-7 — Reflection cache

Alternating authority does not reconstruct the canonical type graph.

### P4-PERF-8 — No ordinary-dispatch regression

Adding `.type` and `TypeForm` must not add unconditional type checks or descriptor allocation to unrelated ordinary sends.

Use existing VM benchmark lanes and add focused allocation counters where practical.

---

## 30. Release invariants

P4 is complete only when every invariant below is true.

| Invariant | Requirement |
|---|---|
| **P4-IDENTITY-GLOBAL** | One semantic type has one authority-independent runtime semantic identity. |
| **P4-NOMINAL-BRIDGE** | Suitable non-generic nominal type values are their class objects. |
| **P4-CONSTRUCTOR-DISTINCT** | Generic class object and generic constructor value are distinct. |
| **P4-CLOSED** | Public runtime type values contain no unresolved parameter, projection, or `Self`. |
| **P4-ONE-ALGEBRA** | Compiler closed operations, static type operations, and runtime type operations share one semantic algebra. |
| **P4-NO-ID-ORDER** | Canonical ordering never depends on process-local numeric IDs. |
| **P4-IDENTITY-AUTHORITY-INDEPENDENT** | Reflection authority cannot affect type identity/hash/relations. |
| **P4-NO-AUTHORITY-LEAK** | Strong-authority cached observation cannot leak to weak authority. |
| **P4-OVERLAY-COLLECTIBLE** | Runtime overlays are collectible and weak interning does not root them. |
| **P4-TYPE-EVIDENCE** | Observable specialization needed by `.type` is retained or exactly reconstructible. |
| **P4-TESTABLE-NOT-WRAPPER** | `Testable<B>` refines the same type value; it is not a wrapper identity. |
| **P4-TESTABLE-REMAINS** | `Testable<B>` remains a proper type and `.testable` remains representable as `Option<Testable<B>>`. |
| **P4-TYPETEST-TRAIT** | `TypeTest<B>` is an orthogonal trait capability and `Testable<B> |= TypeTest<B>` is canonical. |
| **P4-NO-EXISTENTIAL-TYPETEST** | No `TypeTest<B>` annotation or hidden existential representation is introduced. |
| **P4-PORTABLE** | Artifacts never persist VM-local runtime IDs as semantic identity. |
| **P4-LAZY** | Type values materialize only when escaping into runtime value position. |
| **P4-CROSS-POOL** | Equivalent metadata types from distinct pools compare/hash identically. |
| **P4-CLASSIFIER-DISTINCT** | Type-value denotation, type-level classifier, and runtime `.type` remain distinct concepts. |

---

## 31. Search-and-cleanup gates

Before completion, classify all remaining hits for transitional architecture.

Suggested searches:

```bash
rg -n 'AppliedType|UnionType|TupleType|RecordType|CallableType|TypeLambda|SpecialType|SelfType' \
  packages telos-core telos-semantic docs

rg -n 'TypingContextData.*overlay|\.overlay\.type_|RuntimeOverlayTypeId' telos-core

rg -n 'TypingPayload::Descriptor' telos-core

rg -n 'TypeNode::Union|TypeData::Union' telos-semantic telos-type-meta telos-core

rg -n 'Special\(' telos-core/src/typing

rg -n 'kind|shape|display|constructor|testable|isSubtype|isEquivalent' \
  telos-core/src/primitive/typing.rs telos-native-meta packages/universe/src/typing
```

Allowed residual uses must be documented.

No semantic builtin/protocol behavior may be selected by string spelling.

---

## 32. Implementation strategy and patch boundaries

Prefer patch-sized changes that preserve a buildable repository.

Recommended sequence:

```text
Patch 1
    normative/plan closure only

Patch 2
    shared algebra interfaces + pure tests

Patch 3
    Intersection semantic/metadata/artifact support

Patch 4
    Universe TypeShape/protocol declarations/sealing

Patch 5
    CanonicalTypeId + VM base interning + TypeForm tag

Patch 6
    generic constructor bridge + Meta.constructor

Patch 7
    runtime overlay redesign + weak GC interning

Patch 8
    runtime heterogeneous application

Patch 9
    exact type evidence + Object.type

Patch 10
    type constants + LoadTypeConst + portable artifact

Patch 11
    authority-safe shape/reflection refactor

Patch 12
    protocol native adapters + const-native agreement

Patch 13
    cleanup, benchmarks, release gates
```

Do not combine the overlay ownership migration, `.type` instance ABI change, and bytecode/artifact addition in one patch unless repository constraints make separation impossible.

---

## 33. Verification cadence

Use focused tests after each patch.

Avoid long whole-repository commands until the final closure gate.

Suggested progression:

```text
algebra crate/unit tests
semantic type-store/relation focused tests
type-meta codec tests
core typing focused tests
core value representation tests
artifact focused tests
Universe focused semantic/core tests
GC focused tests
benchmark smoke lanes
```

Final release verification should include the repository's current canonical test commands at landing time; do not copy stale script paths from older implementation-state notes without checking the repository.

Always run:

```bash
git diff --check
```

and the type registry validator if still present:

```bash
python3 docs/spec/lang/typing/tools/validate_registry.py
```

---

## 34. Risk register

### R1 — `.type` silently means singleton exactness

**Impact:** catastrophic semantic/API confusion.

**Mitigation:** normatively separate runtime semantic type from `exact(v)` before T8.

### R2 — instance-size inflation

**Impact:** all object instances pay for generic reflection even when unnecessary.

**Mitigation:** class-sufficient fast path; compact specialization token only where needed; measure.

### R3 — global overlay arena leak

**Impact:** user code can create unbounded immortal type forms.

**Mitigation:** heap-backed overlays + weak interner + GC pruning.

### R4 — fingerprint used as equality proof

**Impact:** unsound type identity under collision.

**Mitigation:** structural confirmation in every fingerprint bucket.

### R5 — shared algebra over-couples compiler and VM

**Impact:** lower crate imports solver/runtime concepts and becomes unusable.

**Mitigation:** closed graph traits only; keep epistemic solver states above.

### R6 — context authority leaks through caches

**Impact:** private type structure disclosure.

**Mitigation:** authority-neutral skeleton plus per-observation projection.

### R7 — generic constructor collapses to class object

**Impact:** incorrect kind/application semantics.

**Mitigation:** explicit constructor/class-object bridge and tests before protocol rollout.

### R8 — runtime static generic arguments use object identity

**Impact:** nondeterministic/cross-run inconsistent type identity.

**Mitigation:** post-P2 canonical static-value exactness/fingerprint contract.

### R9 — P4 invents temporary membership semantics

**Impact:** P5 must remove another public behavior path.

**Mitigation:** P4 only classifies testability; P5 owns executable membership.

### R10 — artifact stores VM-local identity

**Impact:** non-portable `.telosc`, invalid cache/reload semantics.

**Mitigation:** artifact validation and explicit prohibition on runtime IDs.

---

## 35. Definition of done

P4 is complete when:

- [ ] normative `.type`, shape-authority, display, and Unit questions are closed;
- [ ] P1 canonical typing identities are final;
- [ ] P2 phase 2b type/static-value separation is in place;
- [ ] shared closed type algebra is used by semantic and runtime closed operations;
- [ ] `Intersection` exists across semantic, metadata, artifact, and runtime representations;
- [ ] union/intersection order is stable and independent of process-local IDs;
- [ ] `ValueTag::TypeForm` exists without changing `Value` size;
- [ ] base types canonicalize VM-wide across metadata pools;
- [ ] generic constructors are distinct from generic class objects;
- [ ] runtime overlays are VM-wide in identity, weakly interned, and collectible;
- [ ] runtime heterogeneous type application supports post-P2 argument categories;
- [ ] every observable runtime value has correct `.type`;
- [ ] generic specialization evidence is retained where observable;
- [ ] `Kind` is returned as intrinsic data, not descriptor classes;
- [ ] `TypeShape` and `Argument` are the public shape API;
- [ ] legacy marker descriptor classes are retired from the public ontology;
- [ ] type protocol selectors are sealed;
- [ ] `TypeTest<B>` is a trait capability, not a proper type, and `Testable<B> |= TypeTest<B>` is represented;
- [ ] `.testable -> Option<Testable<B>>` remains representable and no existential trait value is added;
- [ ] type equality/hash are semantic and representation-independent;
- [ ] `TypingContext` no longer owns semantic type identity;
- [ ] strong-authority shape caches cannot leak to weak authority;
- [ ] type constants are immutable specs with side caches;
- [ ] `LoadTypeConst` or equivalent is portable and validated;
- [ ] P4 type protocol natives use canonical `CallableId` authorization;
- [ ] static/runtime P4 `const native` operations agree on closed inputs;
- [ ] `Testable` remains a refinement of the same value, not a wrapper;
- [ ] `TypeTest<B>` remains orthogonal to the proper-type lattice and its canonical conformance is preserved;
- [ ] no alternate membership evaluator is introduced;
- [ ] artifact round-trip, GC, identity, authority, and performance gates pass;
- [ ] `implementation-state.md` records P4 as implemented only after the above evidence exists.

---

## 36. Handoff to P5

P4 must leave P5 with this exact substrate:

```text
Runtime type value
    ↓
canonical closed type identity
    ↓
closed structural form / exact runtime evidence
    ↓
testability classification
```

P5 then adds:

```text
canonical type
    ↓
certified membership-plan DAG
    ↓
one runtime evaluator

used by:
    is
    runtime RHS is
    type patterns
    catch handlers
    Testable.admits
    Testable.narrow
    reflection matches
    static membership agreement
```

P5 must not need to redesign type identity, generic-specialization evidence, runtime type application, or reflection authority. If it does, P4 is not actually complete.
